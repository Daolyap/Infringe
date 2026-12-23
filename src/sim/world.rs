//! The cell grid: materials, the back wall, blood stains, falling powder and liquid, fire and smoke,
//! debris particles, blasts, and structures that lose their support and come down as pieces.

use super::mat::*;
use crate::rng::{hash2, Rng};
use macroquad::math::{vec2, Vec2};

pub const CH: i32 = 64;
pub const G_DEBRIS: f32 = 900.0;
pub const G_PIECE: f32 = 1000.0;
pub const MAX_PARTS: usize = 14000;

/// The facade over this cell has been blown open (you can see in).
pub const F_OPEN: u8 = 1;
/// The room here is lit at night.
pub const F_LIT: u8 = 2;
/// A floor slab: you jump up through it and stand on it; hold down to drop through.
pub const F_SLAB: u8 = 4;
/// A stair's tread: furniture to walkers, a floor slab to you. Hop on and it carries you up.
pub const F_TREAD: u8 = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PK {
    Debris,
    Blood,
    Gib,
    Spark,
    Smoke,
    Glass,
    Ember,
    Dust,
}

#[derive(Clone, Copy, Debug)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub col: u32,
    pub kind: PK,
    pub mat: u8,
    pub life: f32,
    pub size: u8,
}

#[derive(Clone, Copy, Debug)]
pub struct PCell {
    pub dx: i16,
    pub dy: i16,
    pub mat: u8,
    pub shade: u8,
    pub stain: u8,
}

/// A loose piece of structure falling as one.
pub struct Piece {
    pub cells: Vec<PCell>,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub ang: f32,
    pub av: f32,
    pub samples: Vec<u32>,
    pub mass: f32,
    pub age: f32,
    pub radius: f32,
}

impl Piece {
    #[inline]
    pub fn to_world(&self, c: &PCell) -> (f32, f32) {
        let (s, co) = self.ang.sin_cos();
        let dx = c.dx as f32;
        let dy = c.dy as f32;
        (self.x + dx * co - dy * s, self.y + dx * s + dy * co)
    }
}

#[derive(Clone, Debug)]
pub struct Building {
    pub x0: i32,
    pub x1: i32,
    pub top: i32,
    pub ground: i32,
    pub style: u8,
    pub storeys: u8,
    pub storey_h: i32,
    pub cells0: u32,
    pub cells: u32,
    pub toppled: bool,
    pub dirty: bool,
    pub name: String,
    pub seed: u32,
    /// Facade colour.
    pub face: [u8; 3],
}

#[derive(Clone, Copy, Debug)]
pub enum WEvent {
    /// A falling piece hit something.
    Crash { x: f32, y: f32, speed: f32, mass: f32 },
    Glass { x: f32, y: f32 },
    /// Cells broken by a blast.
    Broke { x: f32, y: f32, n: u32 },
    Toppled { b: usize },
    /// A gas main, riser or tank was broken or caught fire at (x, y). `big` for the gasholder.
    Gas { x: f32, y: f32, big: bool },
    /// A water main burst.
    Burst { x: f32, y: f32 },
}

pub struct World {
    pub w: i32,
    pub h: i32,
    pub ground_y: i32,
    pub mat: Vec<u8>,
    pub shade: Vec<u8>,
    pub stain: Vec<u8>,
    pub bg: Vec<u8>,
    pub flags: Vec<u8>,
    upd: Vec<u8>,
    pub cw: i32,
    pub chh: i32,
    awake: Vec<u8>,
    pub parts: Vec<Particle>,
    pub pieces: Vec<Piece>,
    pub buildings: Vec<Building>,
    pub events: Vec<WEvent>,
    pub rng: Rng,
    pub tick: u32,
    stamp: Vec<u32>,
    gen: u32,
    checks: Vec<(i32, i32, i32, i32)>,
    /// The push of the last blast, given to pieces it cuts loose.
    last_push: Vec2,
    /// Cells broken this run (for the score).
    pub broken_total: u64,
    /// Gravity scale (the moon is about a sixth).
    pub grav_k: f32,
    /// Burst water mains: (x, y, seconds left), each pouring water out.
    pub springs: Vec<(i32, i32, f32)>,
    /// Rain (0-1): puts out fires open to the sky.
    pub rain: f32,
    /// How dry it all is: fire spreads this much faster (a heatwave).
    pub dry: f32,
    /// In orbit: (top of the ceiling skin, bottom of the floor skin). Outside them is vacuum and
    /// nothing falls.
    pub space: Option<(i32, i32)>,
    /// Hills and raised roads, a height for every x (both empty where the map is flat): the
    /// natural surface, and the road, which can run above it on a deck.
    pub land_h: Vec<i16>,
    pub road_h: Vec<i16>,
    /// What the map's builder left for `sim/land.rs` (taken when the game starts).
    pub land_plan: Option<Box<super::land::Land>>,
    /// The level vehicles drive on (`ground_y`, unless the street's over your head).
    pub road_y: i32,
    /// Ways between levels for people on foot: (foot, head).
    pub stairs: Vec<(Vec2, Vec2)>,
    /// What comes loose this tick drops clear of what it broke from for this long (a cave-in's
    /// ragged edges would jam otherwise).
    pub free_fall: f32,
    /// What a map laid out besides its cells (`maps/plan.rs`).
    pub plan: super::maps::plan::Plan,
}

impl World {
    pub fn new(w: i32, h: i32, ground_y: i32, seed: u64) -> World {
        let n = (w * h) as usize;
        let cw = (w + CH - 1) / CH;
        let chh = (h + CH - 1) / CH;
        World {
            w,
            h,
            ground_y,
            mat: vec![AIR; n],
            shade: vec![128; n],
            stain: vec![0; n],
            bg: vec![0; n],
            flags: vec![0; n],
            upd: vec![0; n],
            cw,
            chh,
            awake: vec![0; (cw * chh) as usize],
            parts: Vec::with_capacity(MAX_PARTS),
            pieces: Vec::new(),
            buildings: Vec::new(),
            events: Vec::new(),
            rng: Rng::new(seed ^ 0x5157),
            tick: 1,
            stamp: vec![0; n],
            gen: 0,
            checks: Vec::new(),
            last_push: Vec2::ZERO,
            springs: Vec::new(),
            rain: 0.0,
            dry: 1.0,
            space: None,
            land_h: Vec::new(),
            road_h: Vec::new(),
            land_plan: None,
            road_y: ground_y,
            stairs: Vec::new(),
            free_fall: 0.0,
            plan: Default::default(),
            broken_total: 0,
            grav_k: 1.0,
        }
    }

    #[inline]
    pub fn inb(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.w && y < self.h
    }
    #[inline]
    pub fn idx(&self, x: i32, y: i32) -> usize {
        (y * self.w + x) as usize
    }
    #[inline]
    pub fn get(&self, x: i32, y: i32) -> u8 {
        if self.inb(x, y) {
            self.mat[self.idx(x, y)]
        } else if y >= self.h {
            BEDROCK
        } else {
            AIR
        }
    }
    #[inline]
    pub fn walk_blocked(&self, x: i32, y: i32) -> bool {
        if x < 0 || x >= self.w {
            return true;
        }
        blocks_walk(self.get(x, y))
    }
    #[inline]
    pub fn body_blocked(&self, x: i32, y: i32) -> bool {
        if x < 0 || x >= self.w || y >= self.h {
            return true;
        }
        blocks_body(self.get(x, y))
    }

    /// Place a cell with a fresh random shade.
    pub fn set(&mut self, x: i32, y: i32, m: u8) {
        if !self.inb(x, y) {
            return;
        }
        let i = self.idx(x, y);
        self.mat[i] = m;
        self.flags[i] &= !(F_SLAB | F_TREAD);
        self.shade[i] = 100 + (hash2(x, y, self.tick.wrapping_add(m as u32)) % 57) as u8;
        if m == AIR {
            self.stain[i] = self.stain[i].min(if self.bg[i] != 0 { 255 } else { 0 });
        }
        self.wake(x, y);
    }

    pub fn set_shade(&mut self, x: i32, y: i32, m: u8, shade: u8) {
        if !self.inb(x, y) {
            return;
        }
        let i = self.idx(x, y);
        self.mat[i] = m;
        self.shade[i] = shade;
        self.wake(x, y);
    }

    pub fn wake(&mut self, x: i32, y: i32) {
        let cx = (x / CH).clamp(0, self.cw - 1);
        let cy = (y / CH).clamp(0, self.chh - 1);
        self.awake[(cy * self.cw + cx) as usize] = 3;
        let lx = x % CH;
        let ly = y % CH;
        if lx == 0 && cx > 0 {
            self.awake[(cy * self.cw + cx - 1) as usize] = 3;
        }
        if lx == CH - 1 && cx < self.cw - 1 {
            self.awake[(cy * self.cw + cx + 1) as usize] = 3;
        }
        if ly == 0 && cy > 0 {
            self.awake[((cy - 1) * self.cw + cx) as usize] = 3;
        }
        if ly == CH - 1 && cy < self.chh - 1 {
            self.awake[((cy + 1) * self.cw + cx) as usize] = 3;
        }
    }

    pub fn wake_rect(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        let cx0 = (x0 / CH).clamp(0, self.cw - 1);
        let cx1 = (x1 / CH).clamp(0, self.cw - 1);
        let cy0 = (y0 / CH).clamp(0, self.chh - 1);
        let cy1 = (y1 / CH).clamp(0, self.chh - 1);
        for cy in cy0..=cy1 {
            for cx in cx0..=cx1 {
                self.awake[(cy * self.cw + cx) as usize] = 3;
            }
        }
    }

    pub fn awake_chunks(&self) -> usize {
        self.awake.iter().filter(|a| **a > 0).count()
    }

    /// First cell at or below `y` that blocks walkers, within `maxd`.
    /// Gravity scale at height `y` (none out in space).
    #[inline]
    pub fn grav_at(&self, y: f32) -> f32 {
        match self.space {
            Some((top, bottom)) if y < top as f32 || y > bottom as f32 => 0.0,
            _ => self.grav_k,
        }
    }

    fn height(h: &[i16], x: f32, flat: i32) -> f32 {
        if h.is_empty() { flat as f32 } else { h[(x.max(0.0) as usize).min(h.len() - 1)] as f32 }
    }

    /// The natural surface at `x` (hills; the plain ground elsewhere).
    pub fn land_at(&self, x: f32) -> f32 {
        Self::height(&self.land_h, x, self.ground_y)
    }

    /// The road at `x`: over the hills, or up on its deck.
    pub fn road_at(&self, x: f32) -> f32 {
        Self::height(&self.road_h, x, self.road_y)
    }

    /// Where the police mend and cars park: the natural surface, or the street over a tunnel.
    pub fn street_at(&self, x: f32) -> f32 {
        Self::height(&self.land_h, x, self.road_y)
    }

    /// Which of the two something at height `y` is on.
    pub fn lane_at(&self, x: f32, y: f32) -> f32 {
        let r = self.road_at(x);
        if y <= r + 10.0 { r } else { self.land_at(x) }
    }

    pub fn surface_below(&self, x: i32, y: i32, maxd: i32) -> Option<i32> {
        for d in 0..maxd {
            if self.walk_blocked(x, y + d) {
                return Some(y + d);
            }
        }
        None
    }

    /// March from a to b; the first blocking cell (solid) is returned.
    pub fn raycast(&self, a: Vec2, b: Vec2, see_through_glass: bool) -> Option<Vec2> {
        let d = b - a;
        let n = d.length().ceil().max(1.0) as i32;
        let st = d / n as f32;
        let mut p = a;
        for _ in 0..n {
            p += st;
            let m = self.get(p.x as i32, p.y as i32);
            if kind(m) == Kind::Solid && !(see_through_glass && m == GLASS) {
                return Some(p);
            }
        }
        None
    }

    pub fn line_of_sight(&self, a: Vec2, b: Vec2) -> bool {
        self.raycast(a, b, true).is_none()
    }

    // ------------------------------------------------------------------ cells

    #[inline]
    fn swap(&mut self, a: usize, b: usize) {
        self.mat.swap(a, b);
        self.shade.swap(a, b);
        self.stain.swap(a, b);
    }

    #[inline]
    fn movable_into(mover: u8, target: u8) -> bool {
        if target == AIR {
            return true;
        }
        let km = kind(mover);
        let kt = kind(target);
        match kt {
            Kind::Gas => km != Kind::Gas,
            Kind::Liquid => km == Kind::Powder,
            _ => false,
        }
    }

    pub fn step(&mut self) {
        self.tick = self.tick.wrapping_add(1);
        let t = (self.tick % 255 + 1) as u8;
        let flip = self.tick & 1 == 0;
        let w = self.w;
        let h = self.h;
        for cy in (0..self.chh).rev() {
            for cxi in 0..self.cw {
                let cx = if flip { cxi } else { self.cw - 1 - cxi };
                let ci = (cy * self.cw + cx) as usize;
                if self.awake[ci] == 0 {
                    continue;
                }
                self.awake[ci] -= 1;
                let x0 = cx * CH;
                let y0 = cy * CH;
                let y1 = (y0 + CH).min(h);
                for y in (y0..y1).rev() {
                    for i in 0..CH {
                        let x = if flip { x0 + i } else { x0 + CH - 1 - i };
                        if x >= w {
                            continue;
                        }
                        let id = (y * w + x) as usize;
                        let m = self.mat[id];
                        if m == AIR || self.upd[id] == t {
                            continue;
                        }
                        match kind(m) {
                            Kind::Powder => self.step_powder(x, y, id, m, t),
                            Kind::Liquid => self.step_liquid(x, y, id, m, t),
                            Kind::Gas => self.step_gas(x, y, id, t),
                            Kind::Fire => self.step_fire(x, y, id, t),
                            _ => {}
                        }
                    }
                }
            }
        }
        self.step_springs();
        self.step_parts();
        self.step_pieces();
        self.run_checks();
        self.free_fall = 0.0;
        if self.tick % 30 == 0 {
            self.count_buildings();
        }
    }

    fn try_move(&mut self, x: i32, y: i32, id: usize, nx: i32, ny: i32, m: u8, t: u8) -> bool {
        if !self.inb(nx, ny) {
            return false;
        }
        let j = self.idx(nx, ny);
        if Self::movable_into(m, self.mat[j]) {
            self.swap(id, j);
            self.upd[j] = t;
            self.upd[id] = t;
            self.wake(x, y);
            self.wake(nx, ny);
            return true;
        }
        false
    }

    fn step_powder(&mut self, x: i32, y: i32, id: usize, m: u8, t: u8) {
        if self.try_move(x, y, id, x, y + 1, m, t) {
            return;
        }
        let d = if self.rng.chance(0.5) { 1 } else { -1 };
        // Only slide when there's room beside as well (a steeper, more solid pile).
        for dd in [d, -d] {
            if self.get(x + dd, y) == AIR && self.try_move(x, y, id, x + dd, y + 1, m, t) {
                return;
            }
        }
    }

    fn step_liquid(&mut self, x: i32, y: i32, id: usize, m: u8, t: u8) {
        if self.try_move(x, y, id, x, y + 1, m, t) {
            return;
        }
        let d = if self.rng.chance(0.5) { 1 } else { -1 };
        for dd in [d, -d] {
            if self.try_move(x, y, id, x + dd, y + 1, m, t) {
                return;
            }
        }
        // Spread sideways only while stacked, so a thin film settles and its chunk sleeps.
        let stacked = kind(self.get(x, y - 1)) == Kind::Liquid;
        if stacked {
            for dd in [d, -d] {
                let mut moved = false;
                for s in (1..=3).rev() {
                    let mut clear = true;
                    for k in 1..=s {
                        if self.get(x + dd * k, y) != AIR {
                            clear = false;
                            break;
                        }
                    }
                    if clear && self.try_move(x, y, id, x + dd * s, y, m, t) {
                        moved = true;
                        break;
                    }
                }
                if moved {
                    return;
                }
            }
        }
        // Blood soaks slowly into what it sits on.
        if m == BLOOD && self.rng.chance(0.002) {
            if self.inb(x, y + 1) {
                let j = self.idx(x, y + 1);
                self.stain[j] = self.stain[j].saturating_add(90);
            }
            self.mat[id] = AIR;
            self.stain[id] = 0;
            self.wake(x, y);
        }
    }

    fn step_gas(&mut self, x: i32, y: i32, id: usize, t: u8) {
        let life = self.shade[id];
        if life <= 2 {
            self.mat[id] = AIR;
            self.wake(x, y);
            return;
        }
        self.shade[id] = life - 2;
        self.wake(x, y);
        let dx = self.rng.int(-1, 2);
        if self.get(x + dx, y - 1) == AIR {
            if self.inb(x + dx, y - 1) {
                let j = self.idx(x + dx, y - 1);
                self.swap(id, j);
                self.upd[j] = t;
            }
        } else if self.get(x + dx, y) == AIR && self.inb(x + dx, y) {
            let j = self.idx(x + dx, y);
            self.swap(id, j);
            self.upd[j] = t;
        } else if y == 0 {
            self.mat[id] = AIR;
        }
    }

    fn step_fire(&mut self, x: i32, y: i32, id: usize, t: u8) {
        self.upd[id] = t;
        self.wake(x, y);
        let mut fuel = false;
        for (dx, dy) in [(0, -1), (1, 0), (-1, 0), (0, 1), (1, -1), (-1, -1)] {
            let n = self.get(x + dx, y + dy);
            let b = mat(n).burn;
            if b > 0 {
                fuel = true;
                if self.rng.f() * 255.0 < b as f32 * 0.35 * self.dry {
                    let (nx, ny) = (x + dx, y + dy);
                    if self.inb(nx, ny) {
                        let j = self.idx(nx, ny);
                        self.mat[j] = FIRE;
                        self.shade[j] = 90 + self.rng.int(0, 90) as u8;
                        self.upd[j] = t;
                        self.wake(nx, ny);
                    }
                }
            } else if n == WATER {
                self.mat[id] = SMOKE;
                self.shade[id] = 60;
                return;
            } else if n == GASPIPE || n == GASTANK {
                let (nx, ny) = (x + dx, y + dy);
                let j = self.idx(nx, ny);
                self.mat[j] = FIRE;
                self.shade[j] = 200;
                self.wake(nx, ny);
                self.events.push(WEvent::Gas { x: nx as f32, y: ny as f32, big: n == GASTANK });
            }
        }
        // Rain douses fires out in the open.
        if self.rain > 0.0 && self.rng.chance(self.rain * 0.03) && self.bg[id] == 0 {
            self.mat[id] = SMOKE;
            self.shade[id] = 60;
            return;
        }
        let life = self.shade[id];
        let burn = if fuel { 1 } else { 4 };
        if life <= burn {
            if self.rng.chance(0.15) {
                self.mat[id] = ASH;
                self.shade[id] = 110 + self.rng.int(0, 30) as u8;
            } else {
                self.mat[id] = AIR;
            }
            return;
        }
        self.shade[id] = life - burn;
        if y > 0 && self.get(x, y - 1) == AIR && self.rng.chance(0.06) {
            let j = self.idx(x, y - 1);
            self.mat[j] = SMOKE;
            self.shade[j] = 80 + self.rng.int(0, 80) as u8;
            self.upd[j] = t;
        }
        if self.rng.chance(0.01) {
            { let pp = Particle {
                x: x as f32,
                y: y as f32,
                vx: self.rng.sym() * 20.0,
                vy: -60.0 - self.rng.f() * 60.0,
                col: 0xffb040,
                kind: PK::Ember,
                mat: 0,
                life: 0.6 + self.rng.f(),
                size: 1,
            }; self.parts_push(pp); };
        }
    }

    pub fn ignite(&mut self, x: i32, y: i32, r: i32) {
        for dy in -r..=r {
            for dx in -r..=r {
                if dx * dx + dy * dy > r * r {
                    continue;
                }
                let (px, py) = (x + dx, y + dy);
                let m = self.get(px, py);
                if (m == AIR && self.rng.chance(0.35)) || (mat(m).burn > 0 && self.rng.chance(0.6)) {
                    if self.inb(px, py) {
                        let i = self.idx(px, py);
                        self.mat[i] = FIRE;
                        self.shade[i] = 60 + self.rng.int(0, 120) as u8;
                        self.wake(px, py);
                    }
                }
            }
        }
    }

    // -------------------------------------------------------------- particles

    /// Under a roof or inside a room: a back wall here, or something solid within 80 cells above.
    pub fn indoors_at(&self, x: i32, y: i32) -> bool {
        if self.inb(x, y) && self.bg[self.idx(x, y)] != 0 {
            return true;
        }
        (1..80).any(|d| blocks_body(self.get(x, y - d)))
    }

    pub fn parts_push(&mut self, p: Particle) {
        if self.parts.len() < MAX_PARTS {
            self.parts.push(p);
        } else {
            let i = self.rng.int(0, MAX_PARTS as i32) as usize;
            self.parts[i] = p;
        }
    }

    /// Blood spray: `n` drops from `at` along `dir` with a size gradient.
    pub fn spray_blood(&mut self, at: Vec2, dir: Vec2, n: usize, speed: f32) {
        for _ in 0..n {
            let s = speed * (0.3 + self.rng.f() * 0.9);
            let a = self.rng.sym() * 0.6;
            let d = Vec2::from_angle(a).rotate(dir.normalize_or(vec2(0.0, -1.0)));
            let big = self.rng.chance(0.2);
            let shade = self.rng.int(0, 40) as u32;
            let col = ((110 + shade) << 16) | ((4 + shade / 6) << 8) | (8 + shade / 5);
            { let pp = Particle {
                x: at.x + self.rng.sym() * 2.0,
                y: at.y + self.rng.sym() * 2.0,
                vx: d.x * s,
                vy: d.y * s,
                col,
                kind: PK::Blood,
                mat: BLOOD,
                life: 4.0,
                size: if big { 2 } else { 1 },
            }; self.parts_push(pp); };
        }
    }

    pub fn gibs(&mut self, at: Vec2, vel: Vec2, n: usize, skin: u32) {
        for i in 0..n {
            // Skin, dark meat, pink meat, and the odd shard of bone.
            let col = if i % 7 == 6 { 0xe4dccb } else if i % 3 == 0 { skin } else if i % 3 == 1 { 0x8a1a22 } else { 0xb84850 };
            { let pp = Particle {
                x: at.x + self.rng.sym() * 4.0,
                y: at.y + self.rng.sym() * 6.0,
                vx: vel.x * 0.5 + self.rng.sym() * 260.0,
                vy: vel.y * 0.5 - self.rng.f() * 260.0,
                col,
                kind: PK::Gib,
                mat: GORE,
                life: 6.0,
                size: if self.rng.chance(0.35) { 3 } else { 2 },
            }; self.parts_push(pp); };
        }
    }

    /// Stain everything around `at` with blood (walls, floors, the back wall).
    pub fn splat(&mut self, at: Vec2, r: f32, amount: u8) {
        let ri = r.ceil() as i32;
        let (cx, cy) = (at.x as i32, at.y as i32);
        for dy in -ri..=ri {
            for dx in -ri..=ri {
                let d2 = (dx * dx + dy * dy) as f32;
                if d2 > r * r {
                    continue;
                }
                let (x, y) = (cx + dx, cy + dy);
                if !self.inb(x, y) {
                    continue;
                }
                let i = self.idx(x, y);
                if self.mat[i] == AIR && self.bg[i] == 0 {
                    continue;
                }
                if hash2(x, y, self.tick) % 5 == 0 {
                    continue;
                }
                let k = 1.0 - d2.sqrt() / r;
                self.stain[i] = self.stain[i].saturating_add((amount as f32 * (0.4 + k)) as u8);
            }
        }
        self.wake(cx, cy);
    }

    fn step_parts(&mut self) {
        let dt = crate::DT;
        let mut i = 0;
        while i < self.parts.len() {
            let mut p = self.parts[i];
            p.life -= dt;
            let mut dead = p.life <= 0.0;
            if !dead {
                match p.kind {
                    PK::Smoke | PK::Dust => {
                        p.vy -= 20.0 * dt;
                        p.vx *= 0.98;
                        p.vy *= 0.98;
                        p.x += p.vx * dt;
                        p.y += p.vy * dt;
                    }
                    PK::Ember | PK::Spark => {
                        p.vy += if p.kind == PK::Ember { -10.0 } else { G_DEBRIS * 0.6 * self.grav_at(p.y) } * dt;
                        let nx = p.x + p.vx * dt;
                        let ny = p.y + p.vy * dt;
                        if self.body_blocked(nx as i32, ny as i32) {
                            if p.kind == PK::Ember && self.rng.chance(0.1) {
                                let m = self.get(nx as i32, ny as i32);
                                if mat(m).burn > 0 {
                                    self.ignite(nx as i32, ny as i32, 1);
                                }
                            }
                            dead = true;
                        }
                        p.x = nx;
                        p.y = ny;
                    }
                    _ => {
                        p.vy += G_DEBRIS * self.grav_at(p.y) * dt;
                        p.vx *= 0.995;
                        let sp = (p.vx * p.vx + p.vy * p.vy).sqrt() * dt;
                        let steps = sp.ceil().max(1.0) as i32;
                        let (sx, sy) = (p.vx * dt / steps as f32, p.vy * dt / steps as f32);
                        for _ in 0..steps {
                            let nx = p.x + sx;
                            let ny = p.y + sy;
                            let (ix, iy) = (nx as i32, ny as i32);
                            if iy >= self.h || ix < 0 || ix >= self.w {
                                dead = true;
                                break;
                            }
                            let m = self.get(ix, iy);
                            if blocks_body(m) || kind(m) == Kind::Liquid {
                                dead = self.land_particle(&mut p, ix, iy, m);
                                break;
                            }
                            p.x = nx;
                            p.y = ny;
                        }
                        if p.y < -200.0 {
                            dead = true;
                        }
                    }
                }
            }
            if dead {
                self.parts.swap_remove(i);
            } else {
                self.parts[i] = p;
                i += 1;
            }
        }
    }

    /// A particle hit `m` at (ix, iy). Returns true if it's used up.
    fn land_particle(&mut self, p: &mut Particle, ix: i32, iy: i32, m: u8) -> bool {
        let (px, py) = (p.x as i32, p.y as i32);
        match p.kind {
            PK::Blood => {
                if kind(m) == Kind::Liquid {
                    return true;
                }
                let i = self.idx(ix, iy);
                self.stain[i] = self.stain[i].saturating_add(70 + 30 * p.size);
                if p.size > 1 && self.inb(px, py) && self.get(px, py) == AIR && self.rng.chance(0.35) {
                    self.set(px, py, BLOOD);
                }
                // Splash a little onto the back wall too.
                if self.inb(px, py) {
                    let j = self.idx(px, py);
                    if self.bg[j] != 0 {
                        self.stain[j] = self.stain[j].saturating_add(50);
                    }
                }
                true
            }
            PK::Gib => {
                let speed = (p.vx * p.vx + p.vy * p.vy).sqrt();
                self.splat(vec2(p.x, p.y), 1.5 + p.size as f32 * 0.6, 120);
                if speed > 240.0 && self.rng.chance(0.5) {
                    // Bounce wetly.
                    if self.body_blocked(ix, py) {
                        p.vx = -p.vx * 0.3;
                    } else {
                        p.vy = -p.vy * 0.25;
                        p.vx *= 0.6;
                    }
                    return false;
                }
                self.settle_cell(px, py, GORE, 4);
                true
            }
            PK::Glass => {
                if self.rng.chance(0.4) {
                    p.vy = -p.vy * 0.3;
                    p.vx *= 0.5;
                    return false;
                }
                true
            }
            _ => {
                if p.mat != AIR && kind(m) != Kind::Liquid && self.rng.chance(0.55) {
                    self.settle_cell(px, py, p.mat, 6);
                }
                true
            }
        }
    }

    /// Put a cell at the nearest free spot at or above (x, y); otherwise it's lost.
    pub fn settle_cell(&mut self, x: i32, y: i32, m: u8, up: i32) -> bool {
        for d in 0..up {
            let yy = y - d;
            if self.inb(x, yy) && matches!(kind(self.get(x, yy)), Kind::Empty | Kind::Gas) {
                self.set(x, yy, m);
                return true;
            }
        }
        false
    }

    // ----------------------------------------------------------------- damage

    /// Break everything in a circle whose toughness the power beats. Returns cells broken.
    pub fn blast(&mut self, cx: f32, cy: f32, r: f32, power: f32, push: Vec2) -> u32 {
        let ri = r.ceil() as i32;
        let (ix, iy) = (cx as i32, cy as i32);
        let area = (3.14 * r * r).max(1.0);
        let p_part = (500.0 / area).min(1.0);
        let mut broken = 0u32;
        let mut glass = 0u32;
        // Utilities broken: the ends of the gas run, the top of a riser, a tank, a water main.
        let mut gas: Option<[(i32, i32); 3]> = None;
        let mut tank: Option<(i32, i32)> = None;
        let mut water: Option<(i32, i32)> = None;
        for dy in -ri..=ri {
            for dx in -ri..=ri {
                let d2 = (dx * dx + dy * dy) as f32;
                if d2 > r * r {
                    continue;
                }
                let (x, y) = (ix + dx, iy + dy);
                if !self.inb(x, y) {
                    continue;
                }
                let i = self.idx(x, y);
                let m = self.mat[i];
                if m == AIR {
                    continue;
                }
                let k = kind(m);
                if k == Kind::Gas || k == Kind::Fire {
                    continue;
                }
                let d = d2.sqrt();
                let pw = power * (1.0 - 0.75 * d / r.max(1.0));
                let dir = if d > 0.01 { vec2(dx as f32, dy as f32) / d } else { push.normalize_or(vec2(0.0, -1.0)) };
                let mt = mat(m);
                if k == Kind::Liquid {
                    if self.rng.chance(0.5) {
                        let v = dir * (pw * 1.5 + 60.0) + push * 0.4;
                        { let pp = Particle {
                            x: x as f32,
                            y: y as f32,
                            vx: v.x,
                            vy: v.y - 80.0,
                            col: rgb(shade_color(m, self.shade[i])),
                            kind: if m == BLOOD { PK::Blood } else { PK::Dust },
                            mat: AIR,
                            life: if m == BLOOD { 3.0 } else { 0.5 },
                            size: 1,
                        }; self.parts_push(pp); };
                        self.mat[i] = AIR;
                        self.wake(x, y);
                    }
                    continue;
                }
                if pw > mt.tough {
                    match m {
                        GASPIPE => {
                            let g = gas.get_or_insert([(x, y); 3]);
                            if x < g[0].0 { g[0] = (x, y); }
                            if x > g[1].0 { g[1] = (x, y); }
                            if y < g[2].1 { g[2] = (x, y); }
                        }
                        GASTANK => tank = Some((x, y)),
                        WATERPIPE => water = Some((x, y)),
                        _ => {}
                    }
                    let col = rgb(shade_color(m, self.shade[i]));
                    let stain = self.stain[i];
                    self.mat[i] = AIR;
                    self.stain[i] = if self.bg[i] != 0 { stain / 2 } else { 0 };
                    self.flags[i] |= F_OPEN;
                    broken += 1;
                    if m == GLASS {
                        glass += 1;
                    }
                    if self.rng.f() < p_part || m == GLASS && self.rng.chance(0.5) {
                        let sp = (pw - mt.tough).min(500.0) * 1.2 + 40.0;
                        let v = dir * sp * self.rng.range(0.4, 1.1) + push * self.rng.range(0.3, 0.8);
                        let kind = if m == GLASS { PK::Glass } else { PK::Debris };
                        { let pp = Particle {
                            x: x as f32,
                            y: y as f32,
                            vx: v.x + self.rng.sym() * 40.0,
                            vy: v.y - self.rng.f() * 60.0,
                            col,
                            kind,
                            mat: self.spoil(m),
                            life: 5.0,
                            size: if self.rng.chance(0.15) { 2 } else { 1 },
                        }; self.parts_push(pp); };
                    }
                } else if pw > mt.tough * 0.6 && k == Kind::Solid {
                    // Cracked and scuffed.
                    self.shade[i] = self.shade[i].saturating_sub(10);
                }
            }
        }
        // Expose the inside of buildings round the hole.
        let ro = ri + 10;
        for dy in -ro..=ro {
            for dx in -ro..=ro {
                if dx * dx + dy * dy <= ro * ro && self.inb(ix + dx, iy + dy) {
                    let i = self.idx(ix + dx, iy + dy);
                    self.flags[i] |= F_OPEN;
                }
            }
        }
        if broken > 0 {
            self.broken_total += broken as u64;
            self.wake_rect(ix - ri - 1, iy - ri - 1, ix + ri + 1, iy + ri + 1);
            self.checks.push((ix - ri - 2, iy - ri - 2, ix + ri + 2, iy + ri + 2));
            self.last_push = push;
            self.events.push(WEvent::Broke { x: cx, y: cy, n: broken });
            for b in self.buildings.iter_mut() {
                if ix + ri >= b.x0 && ix - ri <= b.x1 {
                    b.dirty = true;
                }
            }
        }
        if glass > 0 {
            self.events.push(WEvent::Glass { x: cx, y: cy });
        }
        if let Some(g) = gas {
            for (x, y) in g {
                self.events.push(WEvent::Gas { x: x as f32, y: y as f32, big: false });
            }
        }
        if let Some((x, y)) = tank {
            self.events.push(WEvent::Gas { x: x as f32, y: y as f32, big: true });
        }
        if let Some((x, y)) = water {
            if self.springs.len() < 3 && !self.springs.iter().any(|s| (s.0 - x).abs() < 160) {
                // The pressure bursts up through the road above the break.
                for yy in (self.road_y - 1).max(0)..y {
                    for xx in x - 1..=x + 1 {
                        let m = self.get(xx, yy);
                        if m != BEDROCK && m != GASPIPE && kind(m) != Kind::Liquid && self.inb(xx, yy) {
                            self.set(xx, yy, AIR);
                        }
                    }
                }
                self.springs.push((x, y, 8.0));
                self.events.push(WEvent::Burst { x: x as f32, y: y as f32 });
            }
        }
        broken
    }

    /// Burst mains pour water up through their hole until they run dry.
    fn step_springs(&mut self) {
        let dt = crate::DT;
        let mut k = 0;
        while k < self.springs.len() {
            let (x, y, t) = self.springs[k];
            if t <= 0.0 {
                self.springs.swap_remove(k);
                continue;
            }
            self.springs[k].2 = t - dt;
            // Pour out at the top of the water standing over the break.
            let mut placed = 0;
            for dx in [0, -1, 1, -2, 2] {
                let mut yy = y;
                // Through standing water and the pipes in the way, up to the first open cell.
                while yy > 0 && y - yy < 80 && self.get(x + dx, yy) != AIR {
                    yy -= 1;
                }
                if placed < 2 && self.inb(x + dx, yy) && self.get(x + dx, yy) == AIR {
                    self.set(x + dx, yy, WATER);
                    placed += 1;
                }
            }
            // A plume of spray.
            if self.rng.chance(0.6) {
                let pp = Particle { x: x as f32, y: y as f32 - 4.0, vx: self.rng.sym() * 40.0, vy: -160.0 - self.rng.f() * 120.0, col: 0x5a90c0, kind: PK::Debris, mat: WATER, life: 2.0, size: 1 };
                self.parts_push(pp);
            }
            k += 1;
        }
    }

    /// A body hitting a wall that holds: a dent, cracks running out from it, and a smear.
    /// A standing floor slab cell (one-way from below).
    #[inline]
    pub fn slab(&self, x: i32, y: i32) -> bool {
        self.inb(x, y) && {
            let i = self.idx(x, y);
            let f = self.flags[i];
            f & F_SLAB != 0 && (kind(self.mat[i]) == Kind::Solid || f & F_TREAD != 0 && self.mat[i] == POST)
        }
    }

    /// Knocks one loose (powder) cell out as a flying grain. Breaks nothing else.
    pub fn shove(&mut self, x: i32, y: i32, v: Vec2) -> bool {
        if !self.inb(x, y) {
            return false;
        }
        let i = self.idx(x, y);
        let m = self.mat[i];
        if kind(m) != Kind::Powder {
            return false;
        }
        let col = rgb(shade_color(m, self.shade[i]));
        self.mat[i] = AIR;
        self.wake(x, y);
        let pp = Particle { x: x as f32, y: y as f32, vx: v.x + self.rng.sym() * 30.0, vy: v.y - self.rng.f() * 40.0, col, kind: PK::Debris, mat: m, life: 5.0, size: 1 };
        self.parts_push(pp);
        true
    }

    pub fn crack(&mut self, at: Vec2, dir: Vec2, strength: f32) {
        let n = (strength / 30.0).clamp(1.0, 6.0) as i32;
        let len = (strength / 6.0).clamp(4.0, 40.0);
        for _ in 0..n {
            let mut a = dir.y.atan2(dir.x) + std::f32::consts::PI + self.rng.sym() * 1.9;
            let mut p = at;
            for _ in 0..len as i32 {
                a += self.rng.sym() * 0.5;
                p += Vec2::from_angle(a);
                let (x, y) = (p.x as i32, p.y as i32);
                if self.inb(x, y) && kind(self.get(x, y)) == Kind::Solid {
                    let i = self.idx(x, y);
                    self.shade[i] = self.shade[i].saturating_sub(45).max(30);
                }
            }
        }
        self.wake(at.x as i32, at.y as i32);
    }

    /// Darken solids round a fire or explosion.
    pub fn scorch(&mut self, at: Vec2, r: f32) {
        let ri = r as i32;
        for dy in -ri..=ri {
            for dx in -ri..=ri {
                if dx * dx + dy * dy > ri * ri {
                    continue;
                }
                let (x, y) = (at.x as i32 + dx, at.y as i32 + dy);
                if self.inb(x, y) && kind(self.get(x, y)) == Kind::Solid {
                    let i = self.idx(x, y);
                    self.shade[i] = self.shade[i].saturating_sub(18).max(40);
                }
            }
        }
    }

    // -------------------------------------------------------------- structure

    /// Cells cut off from the ground come loose. Floods each island whole: a half-flooded
    /// island would split a standing building.
    fn run_checks(&mut self) {
        if self.checks.is_empty() {
            return;
        }
        let checks = std::mem::take(&mut self.checks);
        self.gen = self.gen.wrapping_add(2);
        if self.gen == 0 {
            self.stamp.iter_mut().for_each(|s| *s = 0);
            self.gen = 2;
        }
        let stable = self.gen;
        let floating = self.gen + 1;
        let mut stack: Vec<u32> = Vec::new();
        let mut island: Vec<u32> = Vec::new();
        const CAP: usize = 160_000;
        for (x0, y0, x1, y1) in checks {
            for y in y0.max(0)..=y1.min(self.h - 1) {
                for x in x0.max(0)..=x1.min(self.w - 1) {
                    let i = self.idx(x, y);
                    if !structural(self.mat[i]) || self.stamp[i] == stable || self.stamp[i] == floating {
                        continue;
                    }
                    if y >= self.ground_y {
                        continue;
                    }
                    // Flood.
                    stack.clear();
                    island.clear();
                    stack.push(i as u32);
                    self.stamp[i] = floating;
                    let mut anchored = false;
                    while let Some(c) = stack.pop() {
                        island.push(c);
                        if island.len() > CAP {
                            anchored = true;
                            break;
                        }
                        let cx = c as i32 % self.w;
                        let cy = c as i32 / self.w;
                        if cy >= self.ground_y {
                            anchored = true;
                            break;
                        }
                        // Up first, so down pops first: the ground is found fast.
                        for (dx, dy) in [(0, -1), (-1, 0), (1, 0), (0, 1)] {
                            let (nx, ny) = (cx + dx, cy + dy);
                            if !self.inb(nx, ny) {
                                continue;
                            }
                            let j = self.idx(nx, ny);
                            if self.stamp[j] == stable {
                                anchored = true;
                                break;
                            }
                            if self.stamp[j] == floating || !structural(self.mat[j]) {
                                continue;
                            }
                            self.stamp[j] = floating;
                            stack.push(j as u32);
                        }
                        if anchored {
                            break;
                        }
                    }
                    if anchored {
                        for &c in island.iter().chain(stack.iter()) {
                            self.stamp[c as usize] = stable;
                        }
                    } else {
                        let cells = std::mem::take(&mut island);
                        self.detach(&cells);
                        island = cells;
                    }
                }
            }
        }
    }

    /// What a cell of `m` ends up as when it's broken. Under a street, earth comes down loose.
    #[inline]
    fn spoil(&self, m: u8) -> u8 {
        if m == DIRT && self.plan.under.is_some() { SPOIL } else { mat(m).rubble }
    }

    /// Look again at what's holding this box up.
    pub fn recheck(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        self.checks.push((x0, y0, x1, y1));
    }

    /// A stair's tread at the feet?
    #[inline]
    pub fn tread(&self, x: i32, y: i32) -> bool {
        self.inb(x, y) && self.flags[self.idx(x, y)] & F_TREAD != 0 && self.slab(x, y)
    }

    fn detach(&mut self, cells: &[u32]) {
        if cells.len() < 24 {
            for &c in cells {
                let (x, y) = (c as i32 % self.w, c as i32 / self.w);
                let m = self.mat[c as usize];
                let col = rgb(shade_color(m, self.shade[c as usize]));
                self.mat[c as usize] = AIR;
                self.wake(x, y);
                { let pp = Particle {
                    x: x as f32,
                    y: y as f32,
                    vx: self.last_push.x * 0.3 + self.rng.sym() * 30.0,
                    vy: self.last_push.y * 0.3,
                    col,
                    kind: if m == GLASS { PK::Glass } else { PK::Debris },
                    mat: self.spoil(m),
                    life: 5.0,
                    size: 1,
                }; self.parts_push(pp); };
            }
            return;
        }
        let mut sx = 0.0f64;
        let mut sy = 0.0f64;
        let (mut x0, mut y0, mut x1, mut y1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
        for &c in cells {
            let (x, y) = (c as i32 % self.w, c as i32 / self.w);
            sx += x as f64;
            sy += y as f64;
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x);
            y1 = y1.max(y);
        }
        let n = cells.len() as f64;
        let (mx, my) = ((sx / n) as f32, (sy / n) as f32);
        let mut pcs = Vec::with_capacity(cells.len());
        let mut samples = Vec::new();
        let mut r2 = 0.0f32;
        for &c in cells {
            let (x, y) = (c as i32 % self.w, c as i32 / self.w);
            let i = c as usize;
            let dx = x as f32 - mx;
            let dy = y as f32 - my;
            r2 = r2.max(dx * dx + dy * dy);
            // Edge cells are the ones that test for collision.
            let edge = [(0, 1), (1, 0), (-1, 0), (0, -1)].iter().any(|(ex, ey)| {
                let (nx, ny) = (x + ex, y + ey);
                !self.inb(nx, ny) || {
                    let j = self.idx(nx, ny);
                    self.stamp[j] != self.gen + 1 || !structural(self.mat[j])
                }
            });
            if edge {
                samples.push(pcs.len() as u32);
            }
            pcs.push(PCell { dx: dx.round() as i16, dy: dy.round() as i16, mat: self.mat[i], shade: self.shade[i], stain: self.stain[i] });
        }
        for &c in cells {
            let i = c as usize;
            self.mat[i] = AIR;
            self.stain[i] = 0;
            self.stamp[i] = 0;
        }
        // Clear the back wall the piece leaves behind, so nothing floats (a hillside keeps its earth).
        let hills = !self.land_h.is_empty();
        for y in y0..=y1 {
            for x in x0..=x1 {
                let i = self.idx(x, y);
                if self.mat[i] == AIR && y < if hills { self.land_at(x as f32) as i32 } else { self.road_y } {
                    self.bg[i] = 0;
                    self.stain[i] = 0;
                }
            }
        }
        self.wake_rect(x0 - 1, y0 - 1, x1 + 1, y1 + 1);
        // Thin the samples on huge pieces.
        if samples.len() > 900 {
            let step = samples.len() / 900 + 1;
            samples = samples.into_iter().step_by(step).collect();
        }
        let mass = cells.len() as f32;
        // Lopsided pieces tip: spin from where the last blow came and the shape's offset.
        let tip = self.last_push.x.signum() * 0.25 + self.rng.sym() * 0.2;
        // A span of deck drops flat between its neighbours instead of swinging into them.
        let flat = hills && x1 - x0 > 150;
        let (swing, tip) = if flat { (0.0, 0.0) } else { (0.15, tip) };
        self.pieces.push(Piece {
            cells: pcs,
            x: mx,
            y: my,
            vx: self.last_push.x * swing,
            vy: self.last_push.y.min(0.0) * 0.1,
            ang: 0.0,
            av: tip / (1.0 + mass / 4000.0),
            samples,
            mass,
            age: if mass > 1500.0 { -self.free_fall } else { 0.0 },
            radius: r2.sqrt(),
        });
        for b in self.buildings.iter_mut() {
            if x1 >= b.x0 && x0 <= b.x1 {
                b.dirty = true;
            }
        }
    }

    fn step_pieces(&mut self) {
        let dt = crate::DT;
        let mut i = 0;
        while i < self.pieces.len() {
            let gk = self.grav_at(self.pieces[i].y);
            let crashed = {
                let p = &mut self.pieces[i];
                p.age += dt;
                p.vy = (p.vy + G_PIECE * gk * dt).min(1400.0);
                p.x += p.vx * dt;
                p.y += p.vy * dt;
                p.ang += p.av * dt;
                let p = &self.pieces[i];
                let mut hit = None;
                for &s in if p.age < 0.0 { &[][..] } else { &p.samples[..] } {
                    let c = &p.cells[s as usize];
                    let (wx, wy) = p.to_world(c);
                    let (x, y) = (wx.round() as i32, wy.round() as i32);
                    if y >= self.h - 1 || x < 0 || x >= self.w {
                        hit = Some(vec2(wx, wy));
                        break;
                    }
                    let m = self.get(x, y);
                    // A span of road isn't held up by the grit falling with it.
                    if blocks_walk(m) && !(kind(m) == Kind::Powder && p.mass > 900.0 && !self.land_h.is_empty() && (y as f32) < self.land_at(wx) - 24.0) {
                        hit = Some(vec2(wx, wy));
                        break;
                    }
                }
                hit
            };
            // A span of road goes through whatever was standing under it, down to the ground.
            let slab = !self.land_h.is_empty() && self.pieces[i].radius > 100.0 && self.pieces[i].mass > 900.0;
            if let Some(at) = crashed.filter(|at| slab && at.y < self.land_at(at.x) - 24.0 && self.pieces[i].age < 3.0) {
                let v = vec2(0.0, self.pieces[i].vy);
                self.blast(at.x, at.y + 4.0, 15.0, 420.0, v);
                self.pieces[i].vy *= 0.97;
                i += 1;
                continue;
            }
            if let Some(at) = crashed {
                let p = self.pieces.swap_remove(i);
                self.crash_piece(p, at);
            } else {
                i += 1;
            }
        }
    }

    fn crash_piece(&mut self, mut p: Piece, at: Vec2) {
        // Step back out of what we hit.
        p.x -= p.vx * crate::DT;
        p.y -= p.vy * crate::DT;
        let speed = (p.vx * p.vx + p.vy * p.vy).sqrt();
        self.events.push(WEvent::Crash { x: at.x, y: at.y, speed, mass: p.mass });
        if speed > 140.0 {
            // Smash what it lands on, in proportion to its weight and speed.
            let power = (speed * 0.35 * p.mass.powf(0.28)).min(600.0);
            let r = (6.0 + p.mass.sqrt() * 0.35).min(46.0);
            let push = vec2(p.vx, p.vy) * 0.4;
            self.blast(at.x, at.y + r * 0.3, r, power, push);
            let shatter = ((speed - 140.0) / 500.0).clamp(0.25, 0.85);
            let n = p.cells.len();
            let pcap = (2500.0 / n as f32).min(1.0);
            for c in p.cells.iter() {
                let (wx, wy) = p.to_world(c);
                if self.rng.f() < shatter {
                    if self.rng.f() < pcap * 1.6 {
                        let col = rgb(shade_color(c.mat, c.shade));
                        let k = if c.mat == GLASS { PK::Glass } else { PK::Debris };
                        { let pp = Particle {
                            x: wx,
                            y: wy - 1.0,
                            vx: p.vx * 0.4 + self.rng.sym() * speed * 0.35,
                            vy: -self.rng.f() * speed * 0.45,
                            col,
                            kind: k,
                            mat: self.spoil(c.mat),
                            life: 5.0,
                            size: if self.rng.chance(0.2) { 2 } else { 1 },
                        }; self.parts_push(pp); };
                    }
                } else {
                    let rm = self.spoil(c.mat);
                    if rm != AIR {
                        self.stamp_cell(wx, wy, rm, c.shade, c.stain);
                    }
                }
            }
            for _ in 0..(p.mass.sqrt() as usize).min(40) {
                let a = vec2(at.x + self.rng.sym() * r, at.y - self.rng.f() * 8.0);
                { let pp = Particle {
                    x: a.x,
                    y: a.y,
                    vx: self.rng.sym() * 60.0,
                    vy: -self.rng.f() * 30.0,
                    col: 0x8a8682,
                    kind: PK::Dust,
                    mat: AIR,
                    life: 1.5 + self.rng.f() * 2.0,
                    size: 3,
                }; self.parts_push(pp); };
            }
            self.checks.push((at.x as i32 - 60, at.y as i32 - 60, at.x as i32 + 60, at.y as i32 + 60));
        } else {
            // Slow: it settles back into the grid as it is.
            for c in p.cells.iter() {
                let (wx, wy) = p.to_world(c);
                self.stamp_cell(wx, wy, c.mat, c.shade, c.stain);
            }
            let r = p.radius as i32 + 2;
            self.checks.push((p.x as i32 - r, p.y as i32 - r, p.x as i32 + r, p.y as i32 + r));
        }
    }

    fn stamp_cell(&mut self, wx: f32, wy: f32, m: u8, shade: u8, stain: u8) {
        let (x, y) = (wx.round() as i32, wy.round() as i32);
        for d in 0..8 {
            let yy = y - d;
            if !self.inb(x, yy) {
                return;
            }
            let i = self.idx(x, yy);
            if matches!(kind(self.mat[i]), Kind::Empty | Kind::Gas | Kind::Fire) {
                self.mat[i] = m;
                self.shade[i] = shade;
                self.stain[i] = stain;
                self.wake(x, yy);
                return;
            }
        }
    }

    pub fn count_buildings(&mut self) {
        for bi in 0..self.buildings.len() {
            if !self.buildings[bi].dirty || self.buildings[bi].toppled {
                continue;
            }
            self.buildings[bi].dirty = false;
            let b = &self.buildings[bi];
            let mut n = 0u32;
            for y in b.top.max(0)..b.ground {
                let row = (y * self.w) as usize;
                for x in b.x0..=b.x1 {
                    if structural(self.mat[row + x as usize]) {
                        n += 1;
                    }
                }
            }
            let b = &mut self.buildings[bi];
            b.cells = n;
            if (n as f32) < b.cells0 as f32 * 0.45 {
                b.toppled = true;
                self.events.push(WEvent::Toppled { b: bi });
            }
        }
    }

    /// Fresh-generated: record how much each building has, for toppling.
    pub fn seal_buildings(&mut self) {
        for b in self.buildings.iter_mut() {
            b.dirty = true;
            b.cells0 = u32::MAX;
        }
        // Count once with a huge baseline so nothing reads as toppled, then set the baseline.
        for bi in 0..self.buildings.len() {
            let b = &self.buildings[bi];
            let mut n = 0u32;
            for y in b.top.max(0)..b.ground {
                for x in b.x0..=b.x1 {
                    if structural(self.mat[(y * self.w + x) as usize]) {
                        n += 1;
                    }
                }
            }
            let b = &mut self.buildings[bi];
            b.cells0 = n;
            b.cells = n;
            b.dirty = false;
        }
        // Nothing generated should be awake or pending.
        self.checks.clear();
        self.awake.iter_mut().for_each(|a| *a = 1);
    }

    pub fn building_at(&self, x: f32) -> Option<usize> {
        self.buildings.iter().position(|b| x >= b.x0 as f32 && x <= b.x1 as f32)
    }
}
