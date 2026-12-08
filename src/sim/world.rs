//! The pixel world: a grid of cells (one cell = 4 cm), updated by falling-sand
//! rules in 64x64 chunks that sleep when nothing in them moves, plus free
//! particles (debris, blood, shards) that fly ballistically and settle back
//! into the grid where they land.
//!
//! Grid y grows downward. Fixed step 1/60 s.

use super::material::{Kind, Mat};
use super::rng::Rng;

pub const CHUNK: usize = 64;
/// Cells per metre (a cell is 4 cm).
pub const CELLS_PER_M: f32 = 25.0;
/// Gravity in cells/s^2 (9.81 m/s^2).
pub const GRAVITY: f32 = 9.81 * CELLS_PER_M;
pub const DT: f32 = 1.0 / 60.0;
/// Live particle cap: past it debris drops straight into the grid.
pub const MAX_PARTICLES: usize = 40_000;
/// Ticks a chunk stays awake after something in it changed.
const KEEP: u8 = 3;

pub const F_BURN: u8 = 1;
/// Fire climbs floor to floor: each tick a burning cell may heat what burns
/// just above a ceiling or slab within this many cells.
pub const CLIMB_PER_TICK: f32 = 0.01;
pub const CLIMB_REACH: i32 = 16;
/// Cell belongs to a rigid body stamped into the grid this tick.
pub const F_BODY: u8 = 2;
/// Furniture: people walk in front of it (bodies and debris still hit it).
pub const F_PROP: u8 = 4;
/// Inside a building (stairs, partitions, columns): solid, but hidden with
/// the rooms behind a shut front wall.
pub const F_INNER: u8 = 8;

#[derive(Clone, Copy, Debug)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub mat: Mat,
    pub shade: u8,
    pub stain: u8,
    /// Seconds in flight; very old ones settle wherever they are.
    pub age: f32,
}

pub struct World {
    pub w: usize,
    pub h: usize,
    pub mat: Vec<u8>,
    pub shade: Vec<u8>,
    pub flags: Vec<u8>,
    /// Remaining life for gases, burn left for burning solids.
    pub life: Vec<u8>,
    /// Blood soaked in (0..255).
    pub stain: Vec<u8>,
    /// The layer behind (interior walls, wallpaper, windows): see `Bg`.
    pub bg: Vec<u8>,
    stamp: Vec<u8>,
    pub cw: usize,
    pub ch: usize,
    keep: Vec<u8>,
    active: Vec<bool>,
    /// Per-chunk local dirty bounding box (x0, y0, x1, y1) inside 0..CHUNK.
    rect: Vec<(u8, u8, u8, u8)>,
    /// Chunks whose cells changed since the rigid-body terrain was rebuilt.
    pub dirty: Vec<bool>,
    pub tick: u64,
    pub rng: Rng,
    pub particles: Vec<Particle>,
    /// Rain now (0..1, set by the game from the sky): fire in the open goes out.
    pub rain: f32,
    /// Panes broken since the game last looked (where, how many cells): for sound.
    pub glass: Vec<(f32, f32, u32)>,
    /// Bodies slammed into walls that held (x, y, speed): game.rs drains it.
    pub slams: Vec<(f32, f32, f32)>,
}

impl World {
    pub fn new(w: usize, h: usize, seed: u64) -> World {
        let n = w * h;
        let cw = w.div_ceil(CHUNK);
        let ch = h.div_ceil(CHUNK);
        World {
            w,
            h,
            mat: vec![0; n],
            shade: vec![128; n],
            flags: vec![0; n],
            life: vec![0; n],
            stain: vec![0; n],
            bg: vec![0; n],
            stamp: vec![0; n],
            cw,
            ch,
            keep: vec![KEEP; cw * ch],
            dirty: vec![true; cw * ch],
            active: vec![true; cw * ch],
            rect: vec![(0, 0, (CHUNK - 1) as u8, (CHUNK - 1) as u8); cw * ch],
            tick: 0,
            rng: Rng::new(seed),
            particles: Vec::new(),
            rain: 0.0,
            glass: Vec::new(),
            slams: Vec::new(),
        }
    }

    #[inline]
    pub fn idx(&self, x: usize, y: usize) -> usize {
        y * self.w + x
    }
    #[inline]
    pub fn inside(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h
    }
    #[inline]
    pub fn get(&self, x: i32, y: i32) -> Mat {
        if !self.inside(x, y) {
            return Mat::Bedrock;
        }
        Mat::from_u8(self.mat[y as usize * self.w + x as usize])
    }

    /// Put a cell (fresh shade, no stain) and wake its neighbourhood.
    pub fn set(&mut self, x: i32, y: i32, m: Mat) {
        if !self.inside(x, y) {
            return;
        }
        let i = self.idx(x as usize, y as usize);
        self.mat[i] = m as u8;
        self.shade[i] = self.rand_shade();
        self.flags[i] = 0;
        self.stain[i] = 0;
        self.life[i] = match m {
            Mat::Fire => 30 + self.rng.below(40) as u8,
            Mat::Smoke => 90 + self.rng.below(120) as u8,
            Mat::Toxin => 160 + self.rng.below(90) as u8,
            Mat::Dust => 0,
            _ => 0,
        };
        self.wake(x as usize, y as usize);
    }

    /// A cell's shade: 128 is the material's colour, the usual spread is
    /// 100..156; patterns (mortar, grain) use the extremes.
    #[inline]
    pub fn rand_shade(&mut self) -> u8 {
        100 + self.rng.below(57) as u8
    }

    /// Put a cell with a chosen shade (patterns from worldgen).
    pub fn set_shade(&mut self, x: i32, y: i32, m: Mat, shade: u8) {
        if !self.inside(x, y) {
            return;
        }
        self.set(x, y, m);
        let i = self.idx(x as usize, y as usize);
        self.shade[i] = shade;
    }

    /// Darken a solid cell where something heavy trod (a sprint's footfall):
    /// nothing breaks, the ground just shows the weight.
    pub fn scuff(&mut self, x: i32, y: i32, by: u8) {
        if !self.inside(x, y) || self.get(x, y).kind() != Kind::Solid {
            return;
        }
        let i = self.idx(x as usize, y as usize);
        self.shade[i] = self.shade[i].saturating_sub(by).max(70);
        self.wake_only(x as usize, y as usize);
    }

    /// Everything changed (a street laid back down): every chunk awake and
    /// the rigid-body terrain rebuilt.
    pub fn wake_all(&mut self) {
        for c in 0..self.cw * self.ch {
            self.dirty[c] = true;
            self.keep[c] = KEEP;
            self.rect[c] = (0, 0, (CHUNK - 1) as u8, (CHUNK - 1) as u8);
        }
    }

    pub fn wake(&mut self, x: usize, y: usize) {
        self.dirty[(y / CHUNK) * self.cw + x / CHUNK] = true;
        self.wake_only(x, y);
    }

    #[inline]
    fn expand_chunk_rect(&mut self, c: usize, x0: usize, y0: usize, x1: usize, y1: usize) {
        let r = &mut self.rect[c];
        let (ax0, ay0, ax1, ay1) = (x0 as u8, y0 as u8, x1.min(CHUNK - 1) as u8, y1.min(CHUNK - 1) as u8);
        if r.0 > r.2 {
            *r = (ax0, ay0, ax1, ay1);
        } else {
            r.0 = r.0.min(ax0);
            r.1 = r.1.min(ay0);
            r.2 = r.2.max(ax1);
            r.3 = r.3.max(ay1);
        }
    }

    /// Wake without marking the terrain dirty (rigid bodies stamping themselves).
    pub fn wake_only(&mut self, x: usize, y: usize) {
        let cx = x / CHUNK;
        let cy = y / CHUNK;
        if cx >= self.cw || cy >= self.ch {
            return;
        }
        let lx = x % CHUNK;
        let ly = y % CHUNK;
        let c = cy * self.cw + cx;
        self.keep[c] = KEEP;
        self.expand_chunk_rect(c, lx.saturating_sub(2), ly.saturating_sub(2), lx + 2, ly + 2);
        if lx <= 1 && cx > 0 {
            let left = cy * self.cw + cx - 1;
            self.keep[left] = KEEP;
            self.expand_chunk_rect(left, CHUNK - 3, ly.saturating_sub(2), CHUNK - 1, ly + 2);
        }
        if lx >= CHUNK - 2 && cx + 1 < self.cw {
            let right = cy * self.cw + cx + 1;
            self.keep[right] = KEEP;
            self.expand_chunk_rect(right, 0, ly.saturating_sub(2), 2, ly + 2);
        }
        if ly <= 1 && cy > 0 {
            let up = (cy - 1) * self.cw + cx;
            self.keep[up] = KEEP;
            self.expand_chunk_rect(up, lx.saturating_sub(2), CHUNK - 3, lx + 2, CHUNK - 1);
        }
        if ly >= CHUNK - 2 && cy + 1 < self.ch {
            let down = (cy + 1) * self.cw + cx;
            self.keep[down] = KEEP;
            self.expand_chunk_rect(down, lx.saturating_sub(2), 0, lx + 2, 2);
        }
    }

    /// Wake everything in a rectangle (after building, blasting, removing a body).
    pub fn wake_rect(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        let cx0 = (x0.max(0) as usize / CHUNK).min(self.cw - 1);
        let cx1 = (x1.max(0) as usize / CHUNK).min(self.cw - 1);
        let cy0 = (y0.max(0) as usize / CHUNK).min(self.ch - 1);
        let cy1 = (y1.max(0) as usize / CHUNK).min(self.ch - 1);
        for cy in cy0..=cy1 {
            for cx in cx0..=cx1 {
                let c = cy * self.cw + cx;
                self.keep[c] = KEEP;
                self.rect[c] = (0, 0, (CHUNK - 1) as u8, (CHUNK - 1) as u8);
            }
        }
    }

    pub fn active_chunks(&self) -> usize {
        self.active.iter().filter(|a| **a).count()
    }

    #[inline]
    fn swap(&mut self, i: usize, j: usize) {
        self.mat.swap(i, j);
        self.shade.swap(i, j);
        self.flags.swap(i, j);
        self.life.swap(i, j);
        self.stain.swap(i, j);
        let s = self.tick as u8;
        self.stamp[i] = s;
        self.stamp[j] = s;
        let (w, _) = (self.w, 0);
        self.wake(i % w, i / w);
        self.wake(j % w, j / w);
    }

    /// Can a cell of `m` move into a cell of `d`?
    #[inline]
    fn can_enter(m: Mat, d: Mat) -> bool {
        if d == Mat::Air {
            return true;
        }
        let dk = d.kind();
        match m.kind() {
            Kind::Powder | Kind::Liquid => {
                matches!(dk, Kind::Gas) || (dk == Kind::Liquid && d.props().density < m.props().density)
            }
            Kind::Gas => dk == Kind::Gas && d.props().density > m.props().density,
            _ => false,
        }
    }

    #[inline]
    fn try_move(&mut self, x: i32, y: i32, nx: i32, ny: i32) -> bool {
        if !self.inside(nx, ny) {
            return false;
        }
        let i = self.idx(x as usize, y as usize);
        let j = self.idx(nx as usize, ny as usize);
        if self.flags[j] & F_BODY != 0 {
            return false;
        }
        let m = Mat::from_u8(self.mat[i]);
        let d = Mat::from_u8(self.mat[j]);
        if Self::can_enter(m, d) {
            self.swap(i, j);
            true
        } else {
            false
        }
    }

    /// One fixed step: cells, then particles.
    pub fn step(&mut self) {
        self.tick = self.tick.wrapping_add(1);
        for c in 0..self.keep.len() {
            self.active[c] = self.keep[c] > 0;
            if !self.active[c] {
                self.rect[c] = (CHUNK as u8, CHUNK as u8, 0, 0);
            }
            self.keep[c] = self.keep[c].saturating_sub(1);
        }
        let left_first = self.tick & 1 == 0;
        let s = self.tick as u8;
        for y in (0..self.h).rev() {
            let cy = y / CHUNK;
            let ly = (y % CHUNK) as u8;
            for k in 0..self.cw {
                let cx = if left_first { k } else { self.cw - 1 - k };
                let ci = cy * self.cw + cx;
                if !self.active[ci] {
                    continue;
                }
                let (rx0, ry0, rx1, ry1) = self.rect[ci];
                if rx0 > rx1 || ly < ry0 || ly > ry1 {
                    continue;
                }
                let x0 = cx * CHUNK + rx0 as usize;
                let x1 = (cx * CHUNK + rx1 as usize + 1).min(self.w);
                if x0 >= x1 {
                    continue;
                }
                for t in 0..(x1 - x0) {
                    let x = if left_first { x0 + t } else { x1 - 1 - t };
                    let i = y * self.w + x;
                    let m = self.mat[i];
                    if m == 0 || self.stamp[i] == s {
                        continue;
                    }
                    let mat = Mat::from_u8(m);
                    if self.flags[i] & F_BURN != 0 {
                        self.burn(x as i32, y as i32, i);
                        continue;
                    }
                    match mat.kind() {
                        Kind::Powder => self.powder(x as i32, y as i32, mat),
                        Kind::Liquid => self.liquid(x as i32, y as i32, mat),
                        Kind::Gas => self.gas(x as i32, y as i32, mat, i),
                        _ => {}
                    }
                }
            }
        }
        self.step_particles();
    }

    fn powder(&mut self, x: i32, y: i32, mat: Mat) {
        if self.try_move(x, y, x, y + 1) {
            return;
        }
        // Rubble piles steeply (it doesn't always slide), dust and sand less so.
        let slide = match mat {
            Mat::BrickRubble | Mat::ConcreteRubble | Mat::Metal => 0.35,
            Mat::Flesh | Mat::Bone => 0.25,
            _ => 0.8,
        };
        if !self.rng.chance(slide) {
            return;
        }
        let d = if self.rng.coin() { 1 } else { -1 };
        if self.try_move(x, y, x + d, y + 1) {
            return;
        }
        if self.try_move(x, y, x - d, y + 1) {
            return;
        }
        // Wet gore slumps: flesh oozes sideways off the top of a heap, so a
        // burst leaves a low, spread mess rather than a cone.
        if matches!(mat, Mat::Flesh | Mat::Bone) {
            let on_heap = !matches!(self.get(x, y + 1).kind(), Kind::Solid);
            let free = |w: &World, dx: i32| matches!(w.get(x + dx, y).kind(), Kind::Empty | Kind::Gas) && !matches!(w.get(x + dx, y + 1).kind(), Kind::Empty | Kind::Gas);
            if on_heap && (free(self, d) || free(self, -d)) {
                let dd = if free(self, d) { d } else { -d };
                if !self.rng.chance(0.5) || !self.try_move(x, y, x + dd, y) {
                    // Not this tick: stay awake so the heap keeps settling.
                    self.keep_awake(x, y);
                }
            }
        }
    }

    fn liquid(&mut self, x: i32, y: i32, mat: Mat) {
        // Emergent chemistry: water quenches fire and burning structure into rising steam.
        if mat == Mat::Water {
            for (dx, dy) in [(0, 1), (0, -1), (-1, 0), (1, 0)] {
                let (nx, ny) = (x + dx, y + dy);
                if !self.inside(nx, ny) {
                    continue;
                }
                let j = self.idx(nx as usize, ny as usize);
                let nm = Mat::from_u8(self.mat[j]);
                if nm == Mat::Fire || self.flags[j] & F_BURN != 0 {
                    if nm == Mat::Fire {
                        self.mat[j] = 0;
                        self.life[j] = 0;
                    } else {
                        self.flags[j] &= !F_BURN;
                        self.life[j] = 0;
                    }
                    self.wake(nx as usize, ny as usize);
                    let i = self.idx(x as usize, y as usize);
                    self.mat[i] = Mat::Smoke as u8;
                    self.shade[i] = 220;
                    self.life[i] = 75 + self.rng.below(45) as u8;
                    self.wake(x as usize, y as usize);
                    return;
                }
            }
        }
        if mat == Mat::Blood && self.soak(x, y) {
            return;
        }
        if self.try_move(x, y, x, y + 1) {
            // Running down a wall leaves wet crimson streaks behind.
            if mat == Mat::Blood && self.rng.chance(0.35) {
                for dx in [-1, 1] {
                    let nx = x + dx;
                    if self.inside(nx, y) && self.get(nx, y).props().absorbs {
                        let j = self.idx(nx as usize, y as usize);
                        self.stain[j] = self.stain[j].saturating_add(22);
                    }
                }
            }
            return;
        }
        let d = if self.rng.coin() { 1 } else { -1 };
        if self.try_move(x, y, x + d, y + 1) || self.try_move(x, y, x - d, y + 1) {
            return;
        }
        // Spread sideways: displace air and gases cleanly so blood settles into flat pools rather than mounds.
        let reach = match mat {
            Mat::Blood => 24,
            Mat::Bile => 8,
            _ => 32,
        };
        // Look both ways along the surface for the lowest place it can reach
        // and drop straight there: heaps run out flat in a few seconds
        // instead of creeping a cell at a time.
        let open = |w: &World, x: i32, y: i32| w.inside(x, y) && matches!(w.get(x, y).kind(), Kind::Empty | Kind::Gas);
        let scan = |w: &World, dir: i32| -> Option<(i32, i32, i32)> {
            let mut best: Option<(i32, i32, i32)> = None;
            let mut cx = x;
            for k in 1..=reach {
                if !open(w, cx + dir, y) {
                    break;
                }
                cx += dir;
                let mut ly = y;
                while ly - y < 24 && open(w, cx, ly + 1) {
                    ly += 1;
                }
                let gain = ly - y;
                if gain > 0 && best.map(|b| gain > b.2).unwrap_or(true) {
                    best = Some((cx, ly, gain));
                }
                let _ = k;
            }
            best
        };
        let pick = match (scan(self, d), scan(self, -d)) {
            (Some(p), Some(q)) => Some(if q.2 > p.2 { q } else { p }),
            (p, q) => p.or(q),
        };
        if let Some((tx, ty, _)) = pick {
            let i = self.idx(x as usize, y as usize);
            let j = self.idx(tx as usize, ty as usize);
            if self.flags[j] & F_BODY == 0 {
                self.swap(i, j);
            }
        }
    }

    /// Blood resting on something absorbent soaks into it (a stain that
    /// stays) now and then.
    fn soak(&mut self, x: i32, y: i32) -> bool {
        let below = self.get(x, y + 1);
        if below.kind() == Kind::Liquid || below == Mat::Air {
            return false;
        }
        // Into gore and grit it soaks fast; into stone and tarmac slowly.
        let k = if below.kind() == Kind::Powder { 0.05 } else { 0.004 };
        if !self.rng.chance(k) {
            // Still wake so the slow soak keeps going.
            self.keep_awake(x, y);
            return false;
        }
        // Soak into the cell below, or a side wall.
        for (dx, dy) in [(0, 1), (-1, 0), (1, 0), (0, -1)] {
            let (nx, ny) = (x + dx, y + dy);
            let m = self.get(nx, ny);
            if self.inside(nx, ny) && m.props().absorbs {
                let j = self.idx(nx as usize, ny as usize);
                self.stain[j] = self.stain[j].saturating_add(70);
                let i = self.idx(x as usize, y as usize);
                // A pool only soaks so far: well-stained ground keeps its pool.
                if self.stain[j] < 250 {
                    self.mat[i] = 0;
                    self.wake(x as usize, y as usize);
                    return true;
                }
            }
        }
        false
    }

    fn keep_awake(&mut self, x: i32, y: i32) {
        let (ux, uy) = (x as usize, y as usize);
        let c = (uy / CHUNK) * self.cw + ux / CHUNK;
        self.keep[c] = self.keep[c].max(1);
        let (lx, ly) = (ux % CHUNK, uy % CHUNK);
        self.expand_chunk_rect(c, lx.saturating_sub(2), ly.saturating_sub(2), lx + 2, ly + 2);
    }

    fn gas(&mut self, x: i32, y: i32, mat: Mat, i: usize) {
        let l = self.life[i];
        if l == 0 {
            self.mat[i] = if mat == Mat::Fire && self.rng.chance(0.3) { Mat::Smoke as u8 } else { 0 };
            self.life[i] = if self.mat[i] != 0 { 60 + self.rng.below(80) as u8 } else { 0 };
            self.wake(x as usize, y as usize);
            return;
        }
        // Toxin lingers (a quarter of the ticks age it) and creeps along low.
        if mat != Mat::Toxin || self.rng.chance(0.25) {
            self.life[i] = l - 1;
        }
        self.keep_awake(x, y);
        if mat == Mat::Toxin {
            if self.rng.chance(0.6) {
                return;
            }
            let (dx, dy) = [(1, 0), (-1, 0), (1, 1), (-1, 1), (0, 1), (0, -1), (1, -1), (-1, -1)][self.rng.below(8) as usize];
            self.try_move(x, y, x + dx, y + dy);
            return;
        }
        if mat == Mat::Fire {
            // Rain puts out fire in the open (under the sky, not indoors).
            if self.rain > 0.0 && self.bg[i] == crate::sim::worldgen::bg::SKY && self.rng.chance(self.rain * 0.08) {
                self.mat[i] = Mat::Smoke as u8;
                self.shade[i] = 220;
                self.life[i] = 40;
                self.wake(x as usize, y as usize);
                return;
            }
            self.ignite_around(x, y, 1.0);
        }
        // Rise with a wobble.
        let r = self.rng.below(10);
        let (dx, dy) = match r {
            0..=4 => (0, -1),
            5 | 6 => (-1, -1),
            7 | 8 => (1, -1),
            _ => (if self.rng.coin() { 1 } else { -1 }, 0),
        };
        if mat == Mat::Smoke && self.rng.chance(0.5) {
            return; // smoke drifts slower
        }
        if !self.try_move(x, y, x + dx, y + dy) {
            let d = if self.rng.coin() { 1 } else { -1 };
            self.try_move(x, y, x + d, y);
        }
    }

    fn ignite_around(&mut self, x: i32, y: i32, k: f32) {
        for (dx, dy) in [(0, 1), (-1, 0), (1, 0), (0, -1)] {
            let (nx, ny) = (x + dx, y + dy);
            if !self.inside(nx, ny) {
                continue;
            }
            let m = self.get(nx, ny);
            // Ice and frost melt near open flame.
            if matches!(m, Mat::Ice | Mat::IceShards) && self.rng.chance(0.22 * k) {
                self.set(nx, ny, Mat::Water);
                continue;
            }
            // Miasma toxin clouds deflagrate into rolling flame when sparked.
            if m == Mat::Toxin && self.rng.chance(0.75 * k) {
                self.flash_toxin(nx, ny);
                continue;
            }
            let f = m.props().flammable;
            if f > 0.0 && self.rng.chance(f * k) {
                let j = self.idx(nx as usize, ny as usize);
                if self.flags[j] & F_BURN == 0 {
                    self.flags[j] |= F_BURN;
                    self.life[j] = 120 + self.rng.below(120) as u8;
                    self.wake(nx as usize, ny as usize);
                }
            }
        }
    }

    /// A burning cell: throws flames into the air around it, spreads, and
    /// burns down to ash.
    fn burn(&mut self, x: i32, y: i32, i: usize) {
        self.keep_awake(x, y);
        let l = self.life[i];
        if l == 0 {
            let m = Mat::from_u8(self.mat[i]);
            self.flags[i] = 0;
            self.mat[i] = if m.kind() == Kind::Solid && self.rng.chance(0.5) { Mat::Ash as u8 } else { 0 };
            self.wake(x as usize, y as usize);
            return;
        }
        self.life[i] = l - 1;
        // Charring darkens it.
        if self.rng.chance(0.05) {
            self.shade[i] = self.shade[i].saturating_sub(6);
        }
        if self.rng.chance(0.3) {
            let (dx, dy) = [(0, -1), (-1, 0), (1, 0), (0, -1), (0, 1)][self.rng.below(5) as usize];
            if self.get(x + dx, y + dy) == Mat::Air && self.inside(x + dx, y + dy) {
                self.set(x + dx, y + dy, Mat::Fire);
            }
        }
        self.ignite_around(x, y, 0.5);
        // Heat climbs: through a ceiling or a slab, what burns above catches.
        if self.rng.chance(CLIMB_PER_TICK) {
            let mut through = false;
            for d in 1..=CLIMB_REACH {
                let (cx, cy) = (x + self.rng.below(5) as i32 - 2, y - d);
                if !self.inside(cx, cy) {
                    break;
                }
                let m = self.get(cx, cy);
                if m.props().flammable > 0.0 {
                    if through {
                        let j = self.idx(cx as usize, cy as usize);
                        if self.flags[j] & F_BURN == 0 {
                            self.flags[j] |= F_BURN;
                            self.life[j] = 120 + self.rng.below(120) as u8;
                            self.wake(cx as usize, cy as usize);
                        }
                        break;
                    }
                } else if m.kind() == Kind::Solid {
                    through = true;
                } else if through {
                    break;
                }
            }
        }
        // Burning powder still falls.
        if Mat::from_u8(self.mat[i]).kind() == Kind::Powder {
            self.try_move(x, y, x, y + 1);
        }
    }

    /// A spark in miasma: the whole connected cloud (gaps of a couple of
    /// cells bridged) goes up at once, a flash through the gas.
    fn flash_toxin(&mut self, x: i32, y: i32) {
        let mut queue = vec![(x, y)];
        let mut n = 0;
        while let Some((cx, cy)) = queue.pop() {
            for dy in -2..=2 {
                for dx in -2..=2 {
                    let (nx, ny) = (cx + dx, cy + dy);
                    if dx * dx + dy * dy > 5 || self.get(nx, ny) != Mat::Toxin {
                        continue;
                    }
                    let j = self.idx(nx as usize, ny as usize);
                    self.mat[j] = Mat::Fire as u8;
                    self.shade[j] = 180;
                    self.life[j] = 36 + self.rng.below(28) as u8;
                    self.wake(nx as usize, ny as usize);
                    n += 1;
                    if n < 400 {
                        queue.push((nx, ny));
                    }
                }
            }
        }
    }

    pub fn ignite(&mut self, x: i32, y: i32, r: i32) {
        for dy in -r..=r {
            for dx in -r..=r {
                if dx * dx + dy * dy > r * r {
                    continue;
                }
                let (nx, ny) = (x + dx, y + dy);
                if !self.inside(nx, ny) {
                    continue;
                }
                let m = self.get(nx, ny);
                if m == Mat::Air {
                    if self.rng.chance(0.3) {
                        self.set(nx, ny, Mat::Fire);
                    }
                } else if m == Mat::Toxin {
                    self.flash_toxin(nx, ny);
                } else if matches!(m, Mat::Ice | Mat::IceShards) {
                    self.set(nx, ny, Mat::Water);
                } else if m.props().flammable > 0.0 {
                    let j = self.idx(nx as usize, ny as usize);
                    self.flags[j] |= F_BURN;
                    self.life[j] = 120 + self.rng.below(120) as u8;
                    self.wake(nx as usize, ny as usize);
                }
            }
        }
    }

    // --- particles --------------------------------------------------------

    pub fn spawn(&mut self, x: f32, y: f32, vx: f32, vy: f32, mat: Mat, shade: u8) {
        self.spawn_stained(x, y, vx, vy, mat, shade, 0)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn spawn_stained(&mut self, x: f32, y: f32, vx: f32, vy: f32, mat: Mat, shade: u8, stain: u8) {
        if self.particles.len() >= MAX_PARTICLES {
            // Over the cap: drop it into the grid where it is.
            self.settle(x as i32, y as i32, mat, shade, stain);
            return;
        }
        self.particles.push(Particle { x, y, vx, vy, mat, shade, stain, age: 0.0 });
    }

    /// The nearest free cell at or above (x, y): where something landing on
    /// a crowded spot ends up.
    fn free_near(&self, x: i32, y: i32) -> Option<(i32, i32)> {
        for k in 0..12 {
            for dx in [0, -1, 1] {
                let (nx, ny) = (x + dx, y - k);
                if self.inside(nx, ny) {
                    let m = self.get(nx, ny);
                    if m == Mat::Air || m.kind() == Kind::Gas {
                        return Some((nx, ny));
                    }
                }
            }
        }
        None
    }

    /// Settle loose material at or near (x, y).
    fn settle(&mut self, x: i32, y: i32, mat: Mat, shade: u8, stain: u8) {
        if let Some((fx, fy)) = self.free_near(x, y) {
            self.place(fx, fy, mat, shade, stain);
        }
    }

    fn place(&mut self, x: i32, y: i32, mat: Mat, shade: u8, stain: u8) {
        let i = self.idx(x as usize, y as usize);
        self.mat[i] = mat as u8;
        self.shade[i] = shade;
        self.stain[i] = stain;
        self.flags[i] = 0;
        self.life[i] = if mat == Mat::Fire { 20 } else { 0 };
        self.wake(x as usize, y as usize);
    }

    fn step_particles(&mut self) {
        let mut ps = std::mem::take(&mut self.particles);
        let mut i = 0;
        while i < ps.len() {
            if self.step_particle(&mut ps[i]) {
                i += 1;
            } else {
                ps.swap_remove(i);
            }
        }
        // Anything spawned while stepping (none yet) joins the list.
        ps.append(&mut self.particles);
        self.particles = ps;
    }

    /// Returns false when the particle is gone (settled or out of the world).
    fn step_particle(&mut self, p: &mut Particle) -> bool {
        p.age += DT;
        let gas = p.mat.kind() == Kind::Gas;
        if gas {
            p.vy -= GRAVITY * 0.05 * DT;
            p.vx *= 0.96;
            p.vy *= 0.96;
        } else {
            p.vy += GRAVITY * DT;
            // Air drag: light stuff slows (mist, dust), heavy keeps going.
            let drag = match p.mat {
                Mat::Dust | Mat::Ash => 0.97,
                Mat::Blood => 0.995,
                _ => 0.999,
            };
            p.vx *= drag;
            p.vy *= drag;
        }
        let dx = p.vx * DT;
        let dy = p.vy * DT;
        let steps = dx.abs().max(dy.abs()).ceil().max(1.0) as i32;
        let sx = dx / steps as f32;
        let sy = dy / steps as f32;
        let (mut px, mut py) = (p.x, p.y);
        for _ in 0..steps {
            let nx = px + sx;
            let ny = py + sy;
            let (cx, cy) = (nx.floor() as i32, ny.floor() as i32);
            if !self.inside(cx, cy) {
                return false;
            }
            let here = self.get(cx, cy);
            let blocked = !(here == Mat::Air || here.kind() == Kind::Gas);
            if blocked {
                return self.land(p, px, py, cx, cy, here, sx, sy);
            }
            px = nx;
            py = ny;
        }
        p.x = px;
        p.y = py;
        if gas && p.age > 1.5 {
            return false;
        }
        if p.age > 8.0 {
            // Stuck somewhere odd: settle where it is.
            let (cx, cy) = (p.x as i32, p.y as i32);
            self.settle(cx, cy, p.mat, p.shade, p.stain);
            return false;
        }
        true
    }

    #[allow(clippy::too_many_arguments)]
    fn land(&mut self, p: &mut Particle, px: f32, py: f32, hx: i32, hy: i32, hit: Mat, sx: f32, sy: f32) -> bool {
        let speed = (p.vx * p.vx + p.vy * p.vy).sqrt();
        let (lx, ly) = (px.floor() as i32, py.floor() as i32);
        // Blood splashes: stains what it hits, part of it stays as a drop.
        if p.mat == Mat::Blood {
            if self.inside(hx, hy) && hit.props().absorbs {
                let j = self.idx(hx as usize, hy as usize);
                self.stain[j] = self.stain[j].saturating_add(60);
                if hit.kind() == Kind::Solid {
                    // Spatter on a wall: the stain is the mark; a drop only now and then.
                    if self.rng.chance(0.75) && hy < ly + 1 && sy.abs() < sx.abs() {
                        return false;
                    }
                }
            }
            self.settle(lx, ly, Mat::Blood, p.shade, 0);
            return false;
        }
        // Hard bits bounce once or twice before they rest.
        let bouncy = matches!(p.mat, Mat::Shards | Mat::Metal | Mat::BrickRubble | Mat::ConcreteRubble | Mat::Bone | Mat::WoodChips);
        if bouncy && speed > 70.0 && p.age < 3.0 {
            let side_hit = sx.abs() > sy.abs();
            if side_hit {
                p.vx = -p.vx * 0.3;
                p.vy *= 0.6;
            } else {
                p.vy = -p.vy * 0.25;
                p.vx *= 0.6;
            }
            p.x = px;
            p.y = py;
            // Flesh and blood stain what they hit.
            return true;
        }
        if matches!(p.mat, Mat::Flesh) && self.inside(hx, hy) && hit.props().absorbs {
            let j = self.idx(hx as usize, hy as usize);
            self.stain[j] = self.stain[j].saturating_add(40);
        }
        if p.mat.kind() != Kind::Gas {
            self.settle(lx, ly, p.mat, p.shade, p.stain);
        }
        false
    }

    // --- damage -----------------------------------------------------------

    /// A blow or blast centred at (cx, cy): every cell within `radius` gets
    /// `energy` falling off linearly with distance; cells that get more than
    /// their toughness break loose as debris particles, thrown outward and
    /// along `push` (cells/s at the centre). Returns how many broke.
    pub fn damage(&mut self, cx: f32, cy: f32, radius: f32, energy: f32, push: (f32, f32)) -> usize {
        let r = radius.ceil() as i32;
        let (ix, iy) = (cx as i32, cy as i32);
        let mut broke = 0;
        let mut spawned = 0usize;
        let mut glass_hit = 0u32;
        // A huge blast doesn't need every cell as a particle.
        let area = (radius * radius * 3.14).max(1.0);
        let keep = (2500.0 / area).clamp(0.12, 1.0);
        for dy in -r..=r {
            for dx in -r..=r {
                let (x, y) = (ix + dx, iy + dy);
                if !self.inside(x, y) {
                    continue;
                }
                let d = ((dx * dx + dy * dy) as f32).sqrt();
                if d > radius {
                    continue;
                }
                let i = self.idx(x as usize, y as usize);
                if self.flags[i] & F_BODY != 0 {
                    continue;
                }
                let m = Mat::from_u8(self.mat[i]);
                if m == Mat::Air {
                    continue;
                }
                let f = 1.0 - d / radius;
                // A rough edge: not a perfect circle.
                let e = energy * f * (0.75 + 0.5 * self.rng.f32());
                let kind = m.kind();
                let loose = matches!(kind, Kind::Powder | Kind::Liquid);
                if !loose && (kind != Kind::Solid || e < m.props().toughness) {
                    continue;
                }
                if loose && e < 8.0 {
                    continue;
                }
                broke += usize::from(!loose);
                if m == Mat::Glass {
                    glass_hit += 1;
                }
                let debris = if loose { m } else { m.props().debris };
                let shade = self.shade[i];
                let stain = self.stain[i];
                self.mat[i] = 0;
                self.flags[i] = 0;
                self.stain[i] = 0;
                self.wake(x as usize, y as usize);
                let (ux, uy) = if d > 0.01 { (dx as f32 / d, dy as f32 / d) } else { (0.0, -1.0) };
                // Speed from the spare energy: just over toughness barely moves.
                let spare = if loose { e } else { e - m.props().toughness };
                let sp = (spare.sqrt() * 14.0).min(900.0) * (0.5 + self.rng.f32());
                let vx = ux * sp + push.0 * f + self.rng.range(-20.0, 20.0);
                let vy = uy * sp + push.1 * f + self.rng.range(-30.0, 10.0);
                if self.rng.chance(keep) || debris == Mat::Shards {
                    self.spawn_stained(x as f32 + 0.5, y as f32 + 0.5, vx, vy, debris, shade, stain);
                    spawned += 1;
                } else if debris.kind() != Kind::Solid {
                    self.place(x, y, debris, shade, stain);
                }
                // Dust hangs where solid things broke.
                if !loose && self.rng.chance(0.04) {
                    self.spawn(x as f32, y as f32, vx * 0.2, vy * 0.2 - 20.0, Mat::Dust, shade);
                }
            }
        }
        let _ = spawned;
        self.wake_rect(ix - r - 1, iy - r - 1, ix + r + 1, iy + r + 1);
        // Glass that broke takes the rest of its pane with it.
        if glass_hit > 0 {
            let n = glass_hit + self.shatter_pane(cx, cy, (radius * 2.5 + 6.0).max(20.0), push);
            self.glass.push((cx, cy, n));
        }
        broke
    }

    /// The pane round (cx, cy): connected glass within `reach` breaks and
    /// flies with the blow, spreading as it goes. Returns the cells broken.
    pub fn shatter_pane(&mut self, cx: f32, cy: f32, reach: f32, push: (f32, f32)) -> u32 {
        let r = reach.ceil() as i32;
        let (ix, iy) = (cx as i32, cy as i32);
        let mut stack = Vec::new();
        for dy in -3..=3 {
            for dx in -3..=3 {
                if self.get(ix + dx, iy + dy) == Mat::Glass {
                    stack.push((ix + dx, iy + dy));
                }
            }
        }
        let mut n = 0;
        let pm = (push.0 * push.0 + push.1 * push.1).sqrt();
        while let Some((x, y)) = stack.pop() {
            if self.get(x, y) != Mat::Glass || (x - ix).abs() > r || (y - iy).abs() > r {
                continue;
            }
            let i = self.idx(x as usize, y as usize);
            let shade = self.shade[i];
            self.mat[i] = 0;
            self.flags[i] = 0;
            self.wake(x as usize, y as usize);
            n += 1;
            // Out along the blow, faster near it, a fan of spread.
            let d = (((x - ix).pow(2) + (y - iy).pow(2)) as f32).sqrt();
            let k = (1.0 - d / reach).max(0.2);
            let base = (pm * 0.7).clamp(90.0, 600.0) * k;
            let (ux, uy) = if pm > 1.0 { (push.0 / pm, push.1 / pm) } else { (0.0, -1.0) };
            let vx = ux * base + self.rng.range(-80.0, 80.0);
            let vy = uy * base + self.rng.range(-110.0, 30.0);
            self.spawn(x as f32 + 0.5, y as f32 + 0.5, vx, vy, Mat::Shards, shade);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                stack.push((x + dx, y + dy));
            }
        }
        n
    }

    /// A spray of blood from (x, y) along (vx, vy) with some spread.
    pub fn blood_spray(&mut self, x: f32, y: f32, vx: f32, vy: f32, n: usize, spread: f32) {
        for _ in 0..n {
            let k = self.rng.range(0.4, 1.2);
            let s = self.rand_shade();
            let jx = self.rng.range(-spread, spread);
            let jy = self.rng.range(-spread, spread);
            self.spawn(x, y, vx * k + jx, vy * k + jy, Mat::Blood, s);
        }
    }

    /// A body slammed into a wall that held: a shallow dent where it hit,
    /// cracks running out from it, and the blood it left smeared into the
    /// surface. `dir` is the way the body was going; `k` 0..1 how hard.
    pub fn crack(&mut self, x: f32, y: f32, dir: (f32, f32), k: f32) {
        let k = k.clamp(0.0, 1.0);
        let solid = |w: &World, x: i32, y: i32| w.inside(x, y) && matches!(w.get(x, y).kind(), Kind::Solid) && w.get(x, y) != Mat::Bedrock && w.flags[w.idx(x as usize, y as usize)] & F_PROP == 0;
        // Find the face it hit, a few cells along its way.
        let (mut fx, mut fy) = (x, y);
        for _ in 0..24 {
            if solid(self, fx as i32, fy as i32) {
                break;
            }
            fx += dir.0;
            fy += dir.1;
        }
        if !solid(self, fx as i32, fy as i32) {
            return;
        }
        // The dent: a bowl of cells knocked out (up to 3 deep).
        let dr = 1.0 + k * 2.5;
        let (cx, cy) = (fx - dir.0 * 1.0, fy - dir.1 * 1.0);
        let ri = dr.ceil() as i32 + 1;
        for oy in -ri..=ri {
            for ox in -ri..=ri {
                let (gx, gy) = (cx as i32 + ox, cy as i32 + oy);
                let d = ((ox * ox + oy * oy) as f32).sqrt();
                if d <= dr * 0.8 && solid(self, gx, gy) && self.get(gx, gy).props().toughness < 200.0 {
                    let s = self.rand_shade();
                    let (m, sh) = (self.get(gx, gy), self.shade[self.idx(gx as usize, gy as usize)]);
                    self.set(gx, gy, Mat::Air);
                    if self.rng.chance(0.5) {
                        let _ = sh;
                        let j = self.rng.range(-40.0, 40.0);
                        self.spawn(gx as f32, gy as f32, -dir.0 * 60.0 + j, -dir.1 * 60.0 - 40.0, m.props().debris, s);
                    }
                } else if d <= dr * 1.6 && solid(self, gx, gy) {
                    // Crushed rim: darker.
                    let i = self.idx(gx as usize, gy as usize);
                    self.shade[i] = self.shade[i].min(84);
                    self.stain[i] = self.stain[i].saturating_add(90);
                }
            }
        }
        // Cracks: a few jagged lines through the wall.
        let lines = 2 + (k * 4.0) as usize;
        for _ in 0..lines {
            let mut a = self.rng.range(0.0, 6.283);
            let (mut px, mut py) = (fx, fy);
            let len = 6.0 + k * 26.0 * self.rng.range(0.5, 1.0);
            let mut t = 0.0;
            while t < len {
                a += self.rng.range(-0.6, 0.6);
                px += a.cos();
                py += a.sin();
                t += 1.0;
                let (gx, gy) = (px as i32, py as i32);
                if !solid(self, gx, gy) {
                    break;
                }
                let i = self.idx(gx as usize, gy as usize);
                self.shade[i] = 34 + self.rng.below(20) as u8;
                // A fork now and then.
                if self.rng.chance(0.06) {
                    a += if self.rng.chance(0.5) { 0.9 } else { -0.9 };
                }
            }
        }
        let (gx, gy) = (fx as usize, fy as usize);
        self.wake_only(gx, gy);
    }

    /// Furniture and street dressing (people and you pass in front of it).
    #[inline]
    pub fn is_prop(&self, x: i32, y: i32) -> bool {
        self.inside(x, y) && self.flags[self.idx(x as usize, y as usize)] & F_PROP != 0
    }

    pub fn count(&self, m: Mat) -> usize {
        self.mat.iter().filter(|c| **c == m as u8).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn floor_world() -> World {
        let mut w = World::new(128, 128, 1);
        for x in 0..128 {
            for y in 120..128 {
                w.set(x, y, Mat::Concrete);
            }
        }
        w
    }

    #[test]
    fn powder_falls_and_piles() {
        let mut w = floor_world();
        for y in 10..30 {
            w.set(64, y, Mat::Sand);
        }
        for _ in 0..400 {
            w.step();
        }
        assert_eq!(w.count(Mat::Sand), 20, "nothing lost");
        // All of it on the floor, spread into a pile wider than one column.
        let mut cols = 0;
        for x in 0..128 {
            if w.get(x, 119) == Mat::Sand {
                cols += 1;
            }
        }
        assert!(cols >= 3, "piled out ({cols} columns)");
        assert_eq!(w.get(64, 10), Mat::Air);
    }

    #[test]
    fn a_heap_of_gore_slumps_into_a_low_wet_pool() {
        let mut w = World::new(256, 128, 1);
        for x in 0..256 {
            for y in 120..128 {
                w.set(x, y, Mat::Concrete);
            }
        }
        // A burst's worth dumped in one spot: blood, flesh, bone.
        for k in 0..600 {
            let m = match k % 10 {
                0 => Mat::Bone,
                1..=5 => Mat::Blood,
                _ => Mat::Flesh,
            };
            let (x, y) = (120 + (k % 16) as i32, 119 - (k / 16) as i32);
            w.set(x, y, m);
        }
        for _ in 0..1500 {
            w.step();
        }
        let tallest = (0..256).map(|x| (0..120).filter(|&y| w.get(x, y) != Mat::Air).count()).max().unwrap();
        assert!(tallest <= 6, "a low heap, not a mound ({tallest} cells tall)");
        let wide = (0..256).filter(|&x| w.get(x, 119) != Mat::Air).count();
        assert!(wide >= 60, "spread out ({wide} cells wide)");
        // Blood in the gore soaks it dark rather than sitting on top.
        let stained = (0..256).flat_map(|x| (100..120).map(move |y| (x, y))).filter(|&(x, y)| w.get(x, y) == Mat::Flesh && w.stain[w.idx(x as usize, y as usize)] > 60).count();
        assert!(stained > 20, "wet flesh ({stained})");
    }

    #[test]
    fn a_slope_of_blood_levels_quickly() {
        let mut w = World::new(256, 128, 1);
        for x in 0..256 {
            for y in 120..128 {
                w.set(x, y, Mat::Concrete);
            }
        }
        for y in 60..120 {
            w.set(200, y, Mat::Concrete);
        }
        // A wedge leaning on a wall: 30 high at the wall, falling away left.
        for x in 170..200 {
            for y in (120 - (x - 169))..120 {
                w.set(x, y, Mat::Blood);
            }
        }
        let n0 = w.count(Mat::Blood);
        for _ in 0..300 {
            w.step();
        }
        let tallest = (0..200).map(|x| (0..120).filter(|&y| w.get(x, y) == Mat::Blood).count()).max().unwrap();
        assert!(tallest <= 4, "levelled in 5 s ({tallest} tall, {} of {n0} left)", w.count(Mat::Blood));
    }

    #[test]
    fn liquid_spreads_flat() {
        let mut w = floor_world();
        for y in 60..90 {
            w.set(64, y, Mat::Water);
        }
        for _ in 0..800 {
            w.step();
        }
        assert_eq!(w.count(Mat::Water), 30);
        // A flat layer: nothing stacked more than 1 high.
        assert_eq!(w.get(64, 118), Mat::Air, "water levelled out");
    }

    #[test]
    fn chunks_sleep_when_still() {
        let mut w = floor_world();
        for _ in 0..10 {
            w.step();
        }
        assert_eq!(w.active_chunks(), 0, "a still world sleeps");
        w.set(10, 10, Mat::Sand);
        w.step();
        assert!(w.active_chunks() >= 1);
    }

    #[test]
    fn damage_breaks_weak_before_strong() {
        let mut w = World::new(128, 128, 2);
        for x in 20..40 {
            for y in 20..40 {
                w.set(x, y, Mat::Glass);
            }
        }
        for x in 60..80 {
            for y in 20..40 {
                w.set(x, y, Mat::Concrete);
            }
        }
        let g = w.damage(30.0, 30.0, 6.0, 40.0, (0.0, 0.0));
        let c = w.damage(70.0, 30.0, 6.0, 40.0, (0.0, 0.0));
        assert!(g > 50, "glass shatters ({g})");
        assert_eq!(c, 0, "the same blow doesn't break concrete");
        let c2 = w.damage(70.0, 30.0, 6.0, 400.0, (0.0, 0.0));
        assert!(c2 > 50, "a big one does ({c2})");
    }

    #[test]
    fn debris_settles_back_into_the_grid() {
        let mut w = floor_world();
        // A closed box so nothing leaves the world.
        for i in 0..128 {
            for t in 0..2 {
                w.set(t, i, Mat::Concrete);
                w.set(127 - t, i, Mat::Concrete);
                w.set(i, t, Mat::Concrete);
            }
        }
        for x in 50..70 {
            for y in 90..110 {
                w.set(x, y, Mat::Brick);
            }
        }
        let before = w.count(Mat::Brick);
        let broke = w.damage(60.0, 100.0, 8.0, 300.0, (0.0, -100.0));
        assert!(broke > 100);
        assert!(!w.particles.is_empty());
        for _ in 0..900 {
            w.step();
        }
        assert!(w.particles.is_empty(), "every piece landed ({} still flying)", w.particles.len());
        let rubble = w.count(Mat::BrickRubble);
        assert_eq!(w.count(Mat::Brick), before - broke);
        // Nearly every broken cell is rubble somewhere (a few fly out of the world).
        assert!(rubble as f32 > broke as f32 * 0.95, "rubble {rubble} of {broke}");
    }

    #[test]
    fn blood_stains_what_it_hits() {
        let mut w = floor_world();
        w.blood_spray(64.0, 60.0, 0.0, 50.0, 200, 30.0);
        for _ in 0..300 {
            w.step();
        }
        let stained = (0..128).filter(|x| w.stain[w.idx(*x, 120)] > 0).count();
        assert!(stained > 5, "the floor took blood ({stained} cells)");
    }

    #[test]
    fn fire_climbs_through_a_ceiling_to_the_floor_above() {
        let mut w = floor_world();
        // A burning room: wooden furniture under a concrete slab, floorboards on top.
        for x in 40..80 {
            for y in 100..120 {
                w.set(x, y, Mat::Wood);
            }
            for y in 90..100 {
                w.set(x, y, Mat::Concrete);
            }
            for y in 86..90 {
                w.set(x, y, Mat::Wood);
            }
        }
        w.ignite(60, 119, 4);
        let mut caught = false;
        for _ in 0..2400 {
            w.step();
            caught |= (40..80).any(|x| (86..90).any(|y| { let i = w.idx(x, y); w.flags[i] & F_BURN != 0 }));
            if caught {
                break;
            }
        }
        assert!(caught, "the floor above caught through the slab");
    }

    #[test]
    fn fire_burns_wood_to_ash() {
        let mut w = floor_world();
        for x in 40..80 {
            for y in 100..120 {
                w.set(x, y, Mat::Wood);
            }
        }
        let wood = w.count(Mat::Wood);
        w.ignite(60, 99, 3);
        for _ in 0..1800 {
            w.step();
        }
        assert!(w.count(Mat::Wood) < wood / 2, "most of it burned ({} of {wood} left)", w.count(Mat::Wood));
    }

    #[test]
    fn a_blow_shatters_the_whole_pane_and_the_shards_fly_with_it() {
        let mut w = World::new(200, 200, 4);
        // A pane 2 wide, 30 tall.
        for y in 60..90 {
            for x in 100..102 {
                w.set(x, y, Mat::Glass);
            }
        }
        w.damage(100.0, 75.0, 2.0, 40.0, (400.0, -50.0));
        assert_eq!(w.count(Mat::Glass), 0, "the whole pane goes");
        assert_eq!(w.glass.len(), 1, "one breakage reported");
        assert!(w.glass[0].2 >= 50);
        let right = w.particles.iter().filter(|p| p.mat == Mat::Shards && (p.vx > 60.0)).count();
        assert!(right * 2 > w.particles.iter().filter(|p| p.mat == Mat::Shards).count(), "most shards fly with the blow");
    }

    #[test]
    fn rain_puts_out_fire_in_the_open_but_not_indoors() {
        use crate::sim::worldgen::bg;
        let run = |rain: f32, back: u8| {
            let mut w = World::new(128, 128, 3);
            w.rain = rain;
            for y in 40..100 {
                for x in 20..100 {
                    let i = w.idx(x, y);
                    w.bg[i] = back;
                }
            }
            let mut lit = 0;
            for t in 0..240 {
                // A steady flame: a new tongue every few ticks.
                if t % 3 == 0 {
                    for x in 50..70 {
                        w.set(x, 90, Mat::Fire);
                    }
                }
                w.step();
                if t > 200 {
                    lit += w.count(Mat::Fire);
                }
            }
            lit
        };
        let dry = run(0.0, bg::SKY);
        let wet = run(1.0, bg::SKY);
        let indoors = run(1.0, bg::PAPER_A);
        assert!(wet * 2 < dry, "rain halves the flames at least: {wet} vs {dry}");
        assert!(indoors * 10 > dry * 8, "under a roof it burns as before: {indoors} vs {dry}");
    }

    #[test]
    fn water_quenches_fire_into_steam_and_spark_ignites_toxin() {
        let mut w = floor_world();
        for x in 50..70 {
            w.set(x, 118, Mat::Toxin);
        }
        assert_eq!(w.count(Mat::Toxin), 20);
        w.ignite(52, 118, 2);
        for _ in 0..45 {
            w.step();
        }
        assert!(w.count(Mat::Toxin) < 5, "the toxin cloud flashed into fire");

        let mut w2 = floor_world();
        for x in 55..65 {
            w2.set(x, 119, Mat::Wood);
        }
        w2.ignite(60, 119, 3);
        for x in 54..66 {
            for y in 110..116 {
                w2.set(x, y, Mat::Water);
            }
        }
        for _ in 0..90 {
            w2.step();
        }
        let burning = (0..w2.w * w2.h).filter(|&i| w2.flags[i] & F_BURN != 0).count();
        assert_eq!(burning, 0, "water extinguished the burning wood");
        assert!(w2.count(Mat::Smoke) > 0, "and flashed into rising steam");
    }
}
