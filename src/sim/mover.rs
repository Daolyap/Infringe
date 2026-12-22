//! Box movement against the grid, shared by you and the supes. Walking never breaks anything:
//! overlaps push out to the nearest free spot, kerbs are stepped up, corners are slipped round.
//! Only a ram (a speed you chose: sprint, dash, boost, being thrown) breaks through.

use super::mat::*;
use super::world::World;
use macroquad::math::{vec2, Vec2};

pub const STEP_UP: i32 = 9;
pub const CORNER: i32 = 7;

#[derive(Clone, Debug)]
pub struct Mover {
    /// Feet, centre. Occupies rows y-h .. y-1, columns x-hw .. x+hw-1.
    pub pos: Vec2,
    pub vel: Vec2,
    pub hw: i32,
    pub h: i32,
    pub on_ground: bool,
    /// Holding down: fall through floor slabs.
    pub drop: bool,
    /// Holding up: take a stair you come to, from the floor or in the air.
    pub climb: bool,
}

#[derive(Default, Debug, Clone)]
pub struct MoveOut {
    pub wall: Option<(f32, f32)>,
    pub landed: Option<f32>,
    pub ceiling: Option<f32>,
    pub rammed: u32,
    pub ram_at: Option<Vec2>,
}

#[derive(Clone, Copy, Debug)]
pub struct Ram {
    pub power: f32,
    pub radius: f32,
}

impl Mover {
    pub fn new(pos: Vec2, hw: i32, h: i32) -> Mover {
        Mover { pos, vel: Vec2::ZERO, hw, h, on_ground: false, drop: false, climb: false }
    }

    fn col_blocked(&self, w: &World, x: i32, y0: i32, y1: i32, plough: bool) -> Option<i32> {
        // Returns the highest blocked row in [y0, y1) (top first), as a distance from the feet.
        for y in y0..y1 {
            let m = w.get(x, y);
            let _ = plough;
            let b = if x < 0 || x >= w.w { true } else { kind(m) == Kind::Solid && !w.slab(x, y) };
            if b {
                return Some(y);
            }
        }
        None
    }

    fn row_blocked(&self, w: &World, y: i32, x: i32, plough: bool) -> bool {
        for xx in x - self.hw..x + self.hw {
            let m = w.get(xx, y);
            let b = if xx < 0 || xx >= w.w || y >= w.h {
                true
            } else if w.slab(xx, y) {
                // Only the top of a slab holds you, and only if you aren't dropping.
                !plough && !self.drop && !w.slab(xx, y - 1)
            } else if plough {
                kind(m) == Kind::Solid
            } else {
                blocks_walk(m)
            };
            if b {
                return true;
            }
        }
        false
    }

    pub fn overlaps(&self, w: &World, at: Vec2) -> bool {
        let (x, y) = (at.x.floor() as i32, at.y.floor() as i32);
        for yy in y - self.h..y {
            if self.row_blocked(w, yy, x, true) {
                return true;
            }
        }
        false
    }

    /// Nearest free spot (up first). Never breaks anything.
    pub fn free_spot(&self, w: &World) -> Option<Vec2> {
        if !self.overlaps(w, self.pos) {
            return Some(self.pos);
        }
        for r in 1..40 {
            let cands = [vec2(0.0, -(r as f32)), vec2(r as f32, 0.0), vec2(-(r as f32), 0.0), vec2(r as f32, -(r as f32)), vec2(-(r as f32), -(r as f32)), vec2(0.0, r as f32)];
            for c in cands {
                let p = self.pos + c;
                if !self.overlaps(w, p) {
                    return Some(p);
                }
            }
        }
        None
    }

    pub fn ground_check(&mut self, w: &World) {
        self.on_ground = self.row_blocked(w, self.pos.y.floor() as i32, self.pos.x.floor() as i32, false);
    }

    /// Sand, rubble and earth never trap you: whatever loose stuff is inside your box is thrown
    /// off to the sides. Returns how many grains went.
    pub fn shed(&self, w: &mut World) -> u32 {
        let (ix, iy) = (self.pos.x.floor() as i32, self.pos.y.floor() as i32);
        let mut n = 0;
        for y in iy - self.h..iy {
            for x in ix - self.hw..ix + self.hw {
                let side = if x < ix { -1.0 } else { 1.0 };
                let up = (iy - y) as f32 / self.h as f32;
                if w.shove(x, y, vec2(side * (70.0 + 50.0 * up) + self.vel.x * 0.4, -60.0 - 90.0 * up)) {
                    n += 1;
                }
            }
        }
        n
    }

    pub fn step(&mut self, w: &mut World, dt: f32, ram: Option<Ram>) -> MoveOut {
        let mut out = MoveOut::default();
        let plough = ram.is_some();
        // Wading: shedding a pile slows you a little, never stops you.
        let shed = self.shed(w);
        if shed > 0 && !plough {
            self.vel.x *= 1.0 - (shed as f32 * 0.004).min(0.25);
        }
        if let Some(p) = self.free_spot(w) {
            if p != self.pos {
                self.pos = p;
            }
        }
        // ---- X
        let dx = self.vel.x * dt;
        let n = dx.abs().ceil() as i32;
        let sx = if n > 0 { dx / n as f32 } else { 0.0 };
        for _ in 0..n {
            let nx = self.pos.x + sx;
            let (ix, iy) = (nx.floor() as i32, self.pos.y.floor() as i32);
            let edge = if sx > 0.0 { ix + self.hw - 1 } else { ix - self.hw };
            if (nx.floor() as i32) == (self.pos.x.floor() as i32) {
                self.pos.x = nx;
                continue;
            }
            match self.col_blocked(w, edge, iy - self.h, iy, plough) {
                None => {
                    self.pos.x = nx;
                    // On a stair: up onto the next tread.
                    let taking = self.climb && self.vel.y > -330.0 || self.on_ground && (ix - self.hw..ix + self.hw).any(|xx| w.tread(xx, iy));
                    let step = if taking && !self.drop && !w.stairs.is_empty() { (1..=STEP_UP).find(|k| w.slab(edge, iy - k)).filter(|k| w.tread(edge, iy - k) || self.on_ground) } else { None };
                    if let Some(first) = step {
                        let rise = (first + 1..=STEP_UP + 1).find(|k| !w.slab(edge, iy - k)).unwrap_or(STEP_UP + 2) - 1;
                        if rise <= STEP_UP && !(1..=rise).any(|k| self.row_blocked(w, iy - self.h - k, ix, true)) {
                            self.pos.y -= rise as f32;
                            self.vel.y = self.vel.y.max(0.0);
                            self.on_ground = true;
                        }
                    }
                }
                Some(top) => {
                    let rise = iy - top;
                    // A kerb or a step: climb it if there's room above.
                    if rise <= STEP_UP && !(1..=rise).any(|k| self.row_blocked(w, iy - self.h - k, ix, plough || !w.land_h.is_empty())) && self.col_blocked(w, edge, iy - self.h - rise, iy - rise, plough).is_none() {
                        self.pos.x = nx;
                        self.pos.y -= rise as f32;
                        continue;
                    }
                    // Diving through a window: flying or sprint-jumping (faster than a run), glass gives way.
                    if !self.on_ground && self.vel.x.abs() > 280.0 {
                        let mut smashed = false;
                        for y in iy - self.h..iy {
                            if w.get(edge, y) == GLASS {
                                out.rammed += w.blast(edge as f32, y as f32, 1.0, 10.0, vec2(self.vel.x * 0.5, 0.0));
                                smashed = true;
                            }
                        }
                        if smashed && self.col_blocked(w, edge, iy - self.h, iy, true).is_none() {
                            out.ram_at = Some(vec2(edge as f32, iy as f32 - self.h as f32 * 0.5));
                            self.pos.x = nx;
                            continue;
                        }
                    }
                    if let Some(r) = ram {
                        let at = vec2(edge as f32 + sx.signum() * 2.0, iy as f32 - self.h as f32 * 0.5);
                        let k = w.blast(at.x, at.y, r.radius, r.power, vec2(self.vel.x, 0.0) * 0.6);
                        out.rammed += k;
                        out.ram_at = Some(at);
                        if self.col_blocked(w, edge, iy - self.h, iy, true).is_none() {
                            self.pos.x = nx;
                            // Every cell you break takes some of your speed: a wall slows you,
                            // a few walls stop you.
                            self.vel.x *= (1.0 - k as f32 * 0.0014).clamp(0.75, 0.985);
                            continue;
                        }
                    }
                    out.wall = Some((sx.signum(), self.vel.x.abs()));
                    self.vel.x = 0.0;
                    break;
                }
            }
        }
        // Hills: keep your feet on the slope going down instead of skipping off every step.
        if self.on_ground && self.vel.y >= 0.0 && self.vel.y < 60.0 && !w.land_h.is_empty() {
            let (ix, iy) = (self.pos.x.floor() as i32, self.pos.y.floor() as i32);
            let reach = 2 + (n as f32 * 0.7) as i32;
            if let Some(d) = (0..=reach).find(|d| self.row_blocked(w, iy + d, ix, false)) {
                self.pos.y = (iy + d) as f32;
            }
        }
        // ---- Y
        let dy = self.vel.y * dt;
        let n = dy.abs().ceil() as i32;
        let sy = if n > 0 { dy / n as f32 } else { 0.0 };
        for _ in 0..n {
            let ny = self.pos.y + sy;
            let (ix, iy) = (self.pos.x.floor() as i32, self.pos.y.floor() as i32);
            if (ny.floor() as i32) == iy {
                self.pos.y = ny;
                continue;
            }
            if sy > 0.0 {
                if self.row_blocked(w, iy, ix, false) {
                    out.landed = Some(self.vel.y);
                    self.vel.y = 0.0;
                    break;
                }
                self.pos.y = ny;
            } else {
                let row = iy - self.h - 1;
                if self.row_blocked(w, row, ix, true) {
                    // Corner correction: slip round the edge we clipped.
                    let mut slipped = false;
                    for k in 1..=CORNER {
                        for s in [1, -1] {
                            let tx = ix + s * k;
                            if !self.row_blocked(w, row, tx, plough) && self.col_blocked(w, if s > 0 { tx + self.hw - 1 } else { tx - self.hw }, iy - self.h, iy, plough).is_none() {
                                self.pos.x += (s * k) as f32;
                                slipped = true;
                                break;
                            }
                        }
                        if slipped {
                            break;
                        }
                    }
                    if slipped {
                        self.pos.y = ny;
                        continue;
                    }
                    if let Some(r) = ram {
                        let at = vec2(self.pos.x, row as f32 - 2.0);
                        let k = w.blast(at.x, at.y, r.radius, r.power, vec2(0.0, self.vel.y) * 0.6);
                        out.rammed += k;
                        out.ram_at = Some(at);
                        if !self.row_blocked(w, row, ix, true) {
                            self.pos.y = ny;
                            self.vel.y *= (1.0 - k as f32 * 0.0014).clamp(0.75, 0.985);
                            continue;
                        }
                    }
                    out.ceiling = Some(-self.vel.y);
                    self.vel.y = 0.0;
                    break;
                }
                self.pos.y = ny;
            }
        }
        self.shed(w);
        self.ground_check(w);
        out
    }
}
