//! Rigid pixel bodies (Noita's approach): when damage cuts part of a
//! structure off from the ground, that island of cells leaves the grid and
//! becomes a rapier2d body. Each tick it is lifted out of the grid, stepped,
//! and stamped back in at its new pose (flagged F_BODY, so the falling sand
//! and the player treat it as solid). A hard landing breaks it: it drops
//! back into the grid where it hit, takes a blow there, and whatever is
//! still cut off becomes new, smaller pieces. Once still it simply becomes
//! grid again.
//!
//! Rapier works in metres; the grid in cells (`CELLS_PER_M`).

use std::collections::HashMap;

use rapier2d::prelude::*;

use super::material::{Kind, Mat};
use super::world::{World, CELLS_PER_M, CHUNK, F_BODY, F_PROP};

const M: f32 = 1.0 / CELLS_PER_M;
/// Velocity change (m/s) in one tick that counts as a crash.
const CRASH_DV: f32 = 3.0;
/// Islands bigger than this are treated as still standing (too costly to
/// trace; a whole street block).
const MAX_ISLAND: usize = 160_000;

#[derive(Clone, Copy)]
struct PCell {
    x: f32,
    y: f32,
    mat: u8,
    shade: u8,
    stain: u8,
}

pub struct Piece {
    pub h: RigidBodyHandle,
    cells: Vec<PCell>,
    stamped: Vec<u32>,
    last_v: Vector,
    still_t: f32,
    pub age: f32,
    /// Half the largest extent in cells (for the crash blow).
    pub size: f32,
    /// In your grip: placed every tick, never crashes or settles.
    pub held: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Crash {
    pub x: f32,
    pub y: f32,
    pub energy: f32,
    pub radius: f32,
    pub vx: f32,
    pub vy: f32,
}

pub struct Bodies {
    pub pw: PhysicsWorld,
    pub pieces: Vec<Piece>,
    terrain: HashMap<usize, ColliderHandle>,
    /// Rows at or below this are the ground: anything reaching them stands.
    pub anchor_y: i32,
    mark: Vec<u32>,
    gen: u32,
    pending: Vec<(i32, i32, i32, i32)>,
    pub crashes: Vec<Crash>,
    pub max_pieces: usize,
}

fn blocks_body(m: Mat) -> bool {
    matches!(m.kind(), Kind::Solid | Kind::Powder)
}

impl Bodies {
    pub fn new(w: &World, anchor_y: i32) -> Bodies {
        let mut pw = PhysicsWorld::default();
        pw.gravity = Vector::new(0.0, 9.81);
        pw.integration_parameters.dt = 1.0 / 60.0;
        Bodies {
            pw,
            pieces: Vec::new(),
            terrain: HashMap::new(),
            anchor_y,
            mark: vec![0; w.w * w.h],
            gen: 0,
            pending: Vec::new(),
            crashes: Vec::new(),
            max_pieces: 60,
        }
    }

    /// Something was damaged in this rectangle: look for cut-off islands
    /// at the end of the tick.
    pub fn check(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        self.pending.push((x0, y0, x1, y1));
    }

    pub fn step(&mut self, w: &mut World) {
        self.crashes.clear();
        self.unstamp(w);
        // Look for islands where things broke.
        let pending = std::mem::take(&mut self.pending);
        for (x0, y0, x1, y1) in pending {
            self.split(w, x0 - 2, y0 - 2, x1 + 2, y1 + 2);
        }
        if self.pieces.is_empty() {
            return;
        }
        self.rebuild_terrain(w);
        self.pw.step();
        let mut i = 0;
        while i < self.pieces.len() {
            let (pos, v, angv) = {
                let b = &self.pw.bodies[self.pieces[i].h];
                (b.translation(), b.linvel(), b.angvel())
            };
            let p = &mut self.pieces[i];
            p.age += 1.0 / 60.0;
            if p.held {
                p.last_v = v;
                p.still_t = 0.0;
                i += 1;
                continue;
            }
            let prev = p.last_v;
            let dv = (v - prev).length();
            let speed_before = prev.length();
            p.last_v = v;
            if v.length() < 0.25 && angv.abs() < 0.2 {
                p.still_t += 1.0 / 60.0;
            } else {
                p.still_t = 0.0;
            }
            let crashed = p.age > 0.08 && dv > CRASH_DV && speed_before > CRASH_DV;
            let out = pos.y * CELLS_PER_M > w.h as f32 + 50.0;
            if crashed || p.still_t > 0.8 || out || p.age > 20.0 {
                let p = self.pieces.swap_remove(i);
                let lv = if crashed { prev } else { v };
                self.settle(w, &p, !out);
                self.pw.remove_body(p.h);
                if crashed {
                    // The blow lands at the leading edge, along the way it fell.
                    let dir = lv.normalize_or_zero();
                    let cx = pos.x * CELLS_PER_M + dir.x * p.size * 0.6;
                    let cy = pos.y * CELLS_PER_M + dir.y * p.size * 0.6;
                    let e = 0.5 * speed_before * speed_before * 18.0;
                    let r = (p.size * 0.6).clamp(10.0, 60.0);
                    w.damage(cx, cy, r, e, (lv.x * CELLS_PER_M * 0.3, -lv.y.abs() * CELLS_PER_M * 0.25));
                    self.crashes.push(Crash { x: cx, y: cy, energy: e, radius: r, vx: lv.x * CELLS_PER_M, vy: lv.y * CELLS_PER_M });
                    self.pending.push((cx as i32 - p.size as i32 - 4, cy as i32 - p.size as i32 - 4, cx as i32 + p.size as i32 + 4, cy as i32 + p.size as i32 + 4));
                }
                continue;
            }
            i += 1;
        }
        self.stamp(w);
    }

    /// Lift every piece out of the grid (its cells there become air).
    fn unstamp(&mut self, w: &mut World) {
        for p in self.pieces.iter_mut() {
            for &i in &p.stamped {
                let i = i as usize;
                if w.flags[i] & F_BODY != 0 {
                    w.mat[i] = 0;
                    w.flags[i] = 0;
                    w.wake_only(i % w.w, i / w.w);
                }
            }
            p.stamped.clear();
        }
    }

    fn stamp(&mut self, w: &mut World) {
        for p in self.pieces.iter_mut() {
            let pose = *self.pw.bodies[p.h].position();
            // Rotated, a grid of cells leaves gaps: stamp each at two offsets.
            let ang = pose.rotation.angle().abs();
            let offs: &[(f32, f32)] = if ang < 0.02 { &[(0.0, 0.0)] } else { &[(-0.25, -0.25), (0.25, 0.25)] };
            for c in &p.cells {
                for &(ox, oy) in offs {
                    let wp = pose.transform_point(Vector::new((c.x + ox) * M, (c.y + oy) * M)) * CELLS_PER_M;
                    let (x, y) = (wp.x.floor() as i32, wp.y.floor() as i32);
                    if !w.inside(x, y) {
                        continue;
                    }
                    let i = w.idx(x as usize, y as usize);
                    let m = Mat::from_u8(w.mat[i]);
                    if w.flags[i] & F_BODY != 0 || m.kind() == Kind::Solid {
                        continue;
                    }
                    if m.kind() == Kind::Powder || m.kind() == Kind::Liquid {
                        // Shove loose stuff out of the way.
                        let (sh, st) = (w.shade[i], w.stain[i]);
                        let v = self.pw.bodies[p.h].linvel() * CELLS_PER_M;
                        let k = w.rng.range(-60.0, 60.0);
                        w.spawn_stained(x as f32 + 0.5, y as f32 - 0.5, v.x * 0.8 + k, v.y * 0.5 - 60.0, m, sh, st);
                    }
                    w.mat[i] = c.mat;
                    w.shade[i] = c.shade;
                    w.stain[i] = c.stain;
                    w.flags[i] = F_BODY;
                    w.life[i] = 0;
                    w.wake_only(x as usize, y as usize);
                    p.stamped.push(i as u32);
                }
            }
        }
    }

    /// Put a piece back into the grid for good where it is.
    fn settle(&mut self, w: &mut World, p: &Piece, keep: bool) {
        if !keep {
            return;
        }
        let pose = *self.pw.bodies[p.h].position();
        for c in &p.cells {
            let wp = pose.transform_point(Vector::new(c.x * M, c.y * M)) * CELLS_PER_M;
            let (x, y) = (wp.x.floor() as i32, wp.y.floor() as i32);
            if !w.inside(x, y) {
                continue;
            }
            let i = w.idx(x as usize, y as usize);
            let m = Mat::from_u8(w.mat[i]);
            if m.kind() == Kind::Solid {
                continue;
            }
            w.mat[i] = c.mat;
            w.shade[i] = c.shade;
            w.stain[i] = c.stain;
            w.flags[i] = 0;
            w.wake(x as usize, y as usize);
        }
    }

    /// Rebuild the fixed colliders of dirty chunks near any piece.
    fn rebuild_terrain(&mut self, w: &mut World) {
        let mut want: Vec<usize> = Vec::new();
        for p in &self.pieces {
            let b = &self.pw.bodies[p.h];
            let c = b.translation() * CELLS_PER_M;
            let v = b.linvel() * CELLS_PER_M;
            let r = p.size + 70.0 + v.length() * 0.1;
            let cx0 = ((c.x - r).max(0.0) as usize / CHUNK).min(w.cw - 1);
            let cx1 = ((c.x + r).max(0.0) as usize / CHUNK).min(w.cw - 1);
            let cy0 = ((c.y - r).max(0.0) as usize / CHUNK).min(w.ch - 1);
            let cy1 = ((c.y + r).max(0.0) as usize / CHUNK).min(w.ch - 1);
            for cy in cy0..=cy1 {
                for cx in cx0..=cx1 {
                    want.push(cy * w.cw + cx);
                }
            }
        }
        want.sort_unstable();
        want.dedup();
        for c in want {
            if !w.dirty[c] && self.terrain.contains_key(&c) {
                continue;
            }
            w.dirty[c] = false;
            if let Some(h) = self.terrain.remove(&c) {
                self.pw.remove_collider(h);
            }
            let (cx, cy) = ((c % w.cw) * CHUNK, (c / w.cw) * CHUNK);
            let rects = greedy(CHUNK, CHUNK, |x, y| {
                let (gx, gy) = (cx + x, cy + y);
                if gx >= w.w || gy >= w.h {
                    return false;
                }
                let i = gy * w.w + gx;
                w.flags[i] & F_BODY == 0 && blocks_body(Mat::from_u8(w.mat[i]))
            });
            if rects.is_empty() {
                continue;
            }
            let shapes: Vec<(Pose, SharedShape)> = rects
                .iter()
                .map(|&(x, y, rw, rh)| {
                    let hx = rw as f32 * 0.5 * M;
                    let hy = rh as f32 * 0.5 * M;
                    (Pose::translation((cx + x) as f32 * M + hx, (cy + y) as f32 * M + hy), SharedShape::cuboid(hx, hy))
                })
                .collect();
            let col = ColliderBuilder::compound(shapes).friction(0.8);
            let h = self.pw.insert_collider(col, None);
            self.terrain.insert(c, h);
        }
    }

    /// Find islands of solid cells in the rectangle that no longer reach
    /// the ground, and turn each into a piece.
    fn split(&mut self, w: &mut World, x0: i32, y0: i32, x1: i32, y1: i32) {
        let (x0, y0) = (x0.max(0), y0.max(0));
        let (x1, y1) = (x1.min(w.w as i32 - 1), y1.min(w.h as i32 - 1).min(self.anchor_y - 1));
        if x1 < x0 || y1 < y0 {
            return;
        }
        self.gen = self.gen.wrapping_add(1);
        if self.gen == 0 {
            self.mark.iter_mut().for_each(|m| *m = 0);
            self.gen = 1;
        }
        let gen = self.gen;
        let mut stack: Vec<u32> = Vec::new();
        let mut island: Vec<u32> = Vec::new();
        for sy in y0..=y1 {
            for sx in x0..=x1 {
                let si = w.idx(sx as usize, sy as usize);
                if self.mark[si] == gen || w.flags[si] & F_BODY != 0 || Mat::from_u8(w.mat[si]).kind() != Kind::Solid {
                    continue;
                }
                // Flood the island.
                stack.clear();
                island.clear();
                stack.push(si as u32);
                self.mark[si] = gen;
                let mut anchored = false;
                while let Some(i) = stack.pop() {
                    let i = i as usize;
                    island.push(i as u32);
                    let (x, y) = ((i % w.w) as i32, (i / w.w) as i32);
                    if island.len() > MAX_ISLAND {
                        // Too big to trace: leave this whole check.
                        return;
                    }
                    if y >= self.anchor_y {
                        // The ground: it stands (don't flood the ground itself).
                        anchored = true;
                        continue;
                    }
                    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        let (nx, ny) = (x + dx, y + dy);
                        if !w.inside(nx, ny) {
                            continue;
                        }
                        let j = w.idx(nx as usize, ny as usize);
                        if self.mark[j] == gen || w.flags[j] & F_BODY != 0 || Mat::from_u8(w.mat[j]).kind() != Kind::Solid {
                            continue;
                        }
                        self.mark[j] = gen;
                        stack.push(j as u32);
                    }
                }
                if anchored {
                    // Everything this flood touched stands; mark what's left
                    // on the stack too so it isn't flooded again.
                    continue;
                }
                if island.len() < 4 {
                    // Crumbs fall as debris.
                    for &i in &island {
                        let i = i as usize;
                        let m = Mat::from_u8(w.mat[i]);
                        let (x, y) = ((i % w.w) as f32, (i / w.w) as f32);
                        let (sh, st) = (w.shade[i], w.stain[i]);
                        w.mat[i] = 0;
                        w.flags[i] = 0;
                        w.wake(i % w.w, i / w.w);
                        w.spawn_stained(x + 0.5, y + 0.5, 0.0, 0.0, m.props().debris, sh, st);
                    }
                    continue;
                }
                if self.pieces.len() >= self.max_pieces {
                    // Too many in flight: it crumbles instead.
                    for &i in &island {
                        let i = i as usize;
                        let m = Mat::from_u8(w.mat[i]);
                        let d = m.props().debris;
                        w.mat[i] = if d.kind() == Kind::Solid { 0 } else { d as u8 };
                        w.flags[i] = 0;
                        w.wake(i % w.w, i / w.w);
                    }
                    continue;
                }
                let isl = island.clone();
                let _ = self.make_piece(w, &isl, true);
            }
        }
    }

    fn make_piece(&mut self, w: &mut World, island: &[u32], clear_bg: bool) -> RigidBodyHandle {
        let (mut sx, mut sy) = (0.0f64, 0.0f64);
        let (mut bx0, mut by0, mut bx1, mut by1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
        for &i in island {
            let (x, y) = ((i as usize % w.w) as i32, (i as usize / w.w) as i32);
            sx += x as f64 + 0.5;
            sy += y as f64 + 0.5;
            bx0 = bx0.min(x);
            by0 = by0.min(y);
            bx1 = bx1.max(x);
            by1 = by1.max(y);
        }
        let n = island.len() as f64;
        let (cx, cy) = ((sx / n) as f32, (sy / n) as f32);
        let bw = (bx1 - bx0 + 1) as usize;
        let bh = (by1 - by0 + 1) as usize;
        let mut grid = vec![false; bw * bh];
        let mut cells = Vec::with_capacity(island.len());
        for &i in island {
            let i = i as usize;
            let (x, y) = ((i % w.w) as i32, (i / w.w) as i32);
            grid[(y - by0) as usize * bw + (x - bx0) as usize] = true;
            cells.push(PCell { x: x as f32 + 0.5 - cx, y: y as f32 + 0.5 - cy, mat: w.mat[i], shade: w.shade[i], stain: w.stain[i] });
            w.mat[i] = 0;
            w.flags[i] &= !F_PROP;
            w.flags[i] = 0;
            w.wake(x as usize, y as usize);
        }
        // The back wall behind it comes down with it: the ruin opens to the sky.
        for y in if clear_bg { by0..=by1 } else { 1..=0 } {
            for x in bx0..=bx1 {
                let i = w.idx(x as usize, y as usize);
                w.bg[i] = 0;
            }
        }
        let rects = greedy(bw, bh, |x, y| grid[y * bw + x]);
        let shapes: Vec<(Pose, SharedShape)> = rects
            .iter()
            .map(|&(x, y, rw, rh)| {
                let hx = rw as f32 * 0.5 * M;
                let hy = rh as f32 * 0.5 * M;
                let lx = (bx0 as f32 + x as f32 - cx) * M + hx;
                let ly = (by0 as f32 + y as f32 - cy) * M + hy;
                // Shrink a hair so neighbours resting flush don't snag.
                (Pose::translation(lx, ly), SharedShape::cuboid((hx - 0.004).max(0.01), (hy - 0.004).max(0.01)))
            })
            .collect();
        let body = RigidBodyBuilder::dynamic().translation(Vector::new(cx * M, cy * M)).ccd_enabled(true).angular_damping(0.4);
        let h = self.pw.insert_body(body);
        self.pw.insert_collider(ColliderBuilder::compound(shapes).density(2.0).friction(0.7).restitution(0.05), Some(h));
        let size = (bw.max(bh) as f32) * 0.5;
        self.pieces.push(Piece { h, cells, stamped: Vec::new(), last_v: Vector::ZERO, still_t: 0.0, age: 0.0, size, held: false });
        h
    }

    /// Tear a lump of structure out at (x, y), up to `r` cells round: it
    /// becomes a piece (to hold and throw). None if there's nothing solid.
    pub fn rip(&mut self, w: &mut World, x: f32, y: f32, r: f32) -> Option<RigidBodyHandle> {
        let mut cells = Vec::new();
        let ri = r.ceil() as i32;
        for dy in -ri..=ri {
            for dx in -ri..=ri {
                // A rough lump, not a circle.
                let k = 1.0 + 0.25 * ((super::rng::hash2(dx, dy, w.tick as u32) % 100) as f32 / 100.0 - 0.5);
                if ((dx * dx + dy * dy) as f32).sqrt() > r * k {
                    continue;
                }
                let (cx, cy) = (x as i32 + dx, y as i32 + dy);
                if !w.inside(cx, cy) || cy >= self.anchor_y {
                    continue;
                }
                let i = w.idx(cx as usize, cy as usize);
                let m = Mat::from_u8(w.mat[i]);
                if m.kind() == Kind::Solid && w.flags[i] & F_BODY == 0 && m != Mat::Bedrock {
                    cells.push(i as u32);
                }
            }
        }
        if cells.len() < 12 {
            return None;
        }
        let h = self.make_piece(w, &cells, true);
        // What it was attached to may now hang free.
        self.check(x as i32 - r as i32 - 40, y as i32 - r as i32 - 40, x as i32 + r as i32 + 40, y as i32 + r as i32 + 40);
        Some(h)
    }

    /// Stamp cells (world x, y, material, shade) into the grid and make
    /// them one piece moving at (vx, vy) cells/s. Cells over solid ground
    /// are skipped.
    pub fn make_from_cells(&mut self, w: &mut World, cells: &[(i32, i32, Mat, u8)], vx: f32, vy: f32, spin: f32) -> Option<RigidBodyHandle> {
        let mut idx = Vec::with_capacity(cells.len());
        for &(x, y, m, sh) in cells {
            if !w.inside(x, y) || y >= self.anchor_y {
                continue;
            }
            let i = w.idx(x as usize, y as usize);
            if Mat::from_u8(w.mat[i]).kind() == Kind::Solid {
                continue;
            }
            w.mat[i] = m as u8;
            w.shade[i] = sh;
            w.stain[i] = 0;
            w.flags[i] = 0;
            idx.push(i as u32);
        }
        if idx.len() < 8 {
            return None;
        }
        let h = self.make_piece(w, &idx, false);
        if let Some(b) = self.pw.bodies.get_mut(h) {
            b.set_linvel(Vector::new(vx * M, vy * M), true);
            b.set_angvel(spin, true);
        }
        Some(h)
    }

    /// Where a piece is (cells), if it still exists.
    pub fn position(&self, h: RigidBodyHandle) -> Option<(f32, f32)> {
        self.pieces.iter().find(|p| p.h == h).map(|p| {
            let t = self.pw.bodies[p.h].translation() * CELLS_PER_M;
            (t.x, t.y)
        })
    }

    pub fn set_held(&mut self, h: RigidBodyHandle, held: bool) {
        if let Some(p) = self.pieces.iter_mut().find(|p| p.h == h) {
            p.held = held;
            p.age = 0.0;
        }
    }

    pub fn exists(&self, h: RigidBodyHandle) -> bool {
        self.pieces.iter().any(|p| p.h == h)
    }

    /// Put a held piece at (x, y) cells, moving with (vx, vy) cells/s.
    pub fn place(&mut self, h: RigidBodyHandle, x: f32, y: f32, vx: f32, vy: f32) {
        if let Some(b) = self.pw.bodies.get_mut(h) {
            b.set_translation(Vector::new(x * M, y * M), true);
            b.set_linvel(Vector::new(vx * M, vy * M), true);
            b.set_angvel(b.angvel() * 0.9, true);
        }
    }

    /// Let go of a piece with this velocity (cells/s) and a spin.
    pub fn throw(&mut self, h: RigidBodyHandle, vx: f32, vy: f32, spin: f32) {
        self.set_held(h, false);
        if let Some(b) = self.pw.bodies.get_mut(h) {
            b.set_linvel(Vector::new(vx * M, vy * M), true);
            b.set_angvel(spin, true);
        }
    }

    /// Velocity (cells/s) of the piece covering (x, y), if any.
    pub fn velocity_at(&self, w: &World, x: f32, y: f32) -> Option<(f32, f32)> {
        if !w.inside(x as i32, y as i32) || w.flags[w.idx(x as usize, y as usize)] & F_BODY == 0 {
            return None;
        }
        let mut best: Option<(f32, Vector)> = None;
        for p in &self.pieces {
            let b = &self.pw.bodies[p.h];
            let c = b.translation() * CELLS_PER_M;
            let d = (c - Vector::new(x, y)).length();
            if d < p.size * 1.5 && best.map(|(bd, _)| d < bd).unwrap_or(true) {
                best = Some((d, b.linvel() * CELLS_PER_M));
            }
        }
        best.map(|(_, v)| (v.x, v.y))
    }

    pub fn cells_in_flight(&self) -> usize {
        self.pieces.iter().map(|p| p.cells.len()).sum()
    }
}

/// Greedy rectangles over a w x h mask: (x, y, width, height).
pub fn greedy(w: usize, h: usize, solid: impl Fn(usize, usize) -> bool) -> Vec<(usize, usize, usize, usize)> {
    let mut used = vec![false; w * h];
    let mut out = Vec::new();
    for y in 0..h {
        let mut x = 0;
        while x < w {
            if used[y * w + x] || !solid(x, y) {
                x += 1;
                continue;
            }
            let mut rw = 1;
            while x + rw < w && !used[y * w + x + rw] && solid(x + rw, y) {
                rw += 1;
            }
            let mut rh = 1;
            'grow: while y + rh < h {
                for k in 0..rw {
                    if used[(y + rh) * w + x + k] || !solid(x + k, y + rh) {
                        break 'grow;
                    }
                }
                rh += 1;
            }
            for yy in y..y + rh {
                for xx in x..x + rw {
                    used[yy * w + xx] = true;
                }
            }
            out.push((x, y, rw, rh));
            x += rw;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A floor, a column on it and a slab on the column.
    fn tower() -> World {
        let mut w = World::new(256, 256, 5);
        for x in 0..256 {
            for y in 220..256 {
                w.set(x, y, Mat::Concrete);
            }
        }
        for y in 120..220 {
            for x in 120..136 {
                w.set(x, y, Mat::Brick);
            }
        }
        for y in 110..120 {
            for x in 80..176 {
                w.set(x, y, Mat::Concrete);
            }
        }
        w
    }

    #[test]
    fn greedy_covers_the_mask() {
        let r = greedy(4, 3, |x, y| !(x == 1 && y == 1));
        let area: usize = r.iter().map(|q| q.2 * q.3).sum();
        assert_eq!(area, 11);
    }

    #[test]
    fn a_standing_structure_stays() {
        let mut w = tower();
        let mut b = Bodies::new(&w, 220);
        b.check(0, 0, 255, 219);
        b.step(&mut w);
        assert!(b.pieces.is_empty());
    }

    #[test]
    fn cutting_the_column_drops_the_slab_and_it_breaks_on_landing() {
        let mut w = tower();
        let mut b = Bodies::new(&w, 220);
        let slab = w.count(Mat::Concrete);
        // Knock a hole through the column.
        for y in [150.0, 170.0, 190.0] {
            w.damage(128.0, y, 14.0, 3000.0, (0.0, 0.0));
        }
        b.check(110, 130, 150, 210);
        b.step(&mut w);
        assert!(!b.pieces.is_empty(), "the top came loose");
        let mut crashed = false;
        let mut lowest = 0.0f32;
        for _ in 0..240 {
            b.step(&mut w);
            w.step();
            crashed |= !b.crashes.is_empty();
            if std::env::var("DBG").is_ok() {
                let v: Vec<String> = b.pieces.iter().map(|p| { let bb = &b.pw.bodies[p.h]; format!("{:.0},{:.0} v{:.1} n{}", bb.translation().x * CELLS_PER_M, bb.translation().y * CELLS_PER_M, bb.linvel().length(), p.cells.len()) }).collect();
                println!("{v:?} crashes {:?}", b.crashes);
            }
            for p in &b.pieces {
                lowest = lowest.max(b.pw.bodies[p.h].translation().y * CELLS_PER_M);
            }
        }
        assert!(crashed, "it crashed down");
        assert!(lowest > 128.0, "it fell (lowest centre {lowest})");
        // The slab's cells are mostly still in the world (grid or debris).
        let now = w.count(Mat::Concrete) + w.count(Mat::ConcreteRubble) + b.cells_in_flight();
        assert!(now as f32 > slab as f32 * 0.8, "{now} of {slab}");
        // Nothing hangs where the slab was.
        let left = (80..176).filter(|x| w.get(*x, 112) == Mat::Concrete).count();
        assert!(left < 10, "the slab left its perch ({left} cells still up there)");
    }
}
