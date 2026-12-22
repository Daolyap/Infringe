//! What a map lays out besides its cells: a painted back wall, stairs, station signs, cell doors.
//! `World::plan` holds it; empty on the maps that don't use it.

use crate::rng::hash2;
use crate::sim::body::{Pose, PoseArgs};
use crate::sim::gen::Gen;
use crate::sim::mat::*;
use crate::sim::people::{Act, Person};
use crate::sim::world::{World, F_SLAB, F_TREAD};
use macroquad::math::{vec2, Vec2};

/// The back-wall index that means "look at the mural".
pub const MURAL: u8 = 255;
/// A mural cell that gives off its own light.
pub const GLOW: u32 = 0x0200_0000;
const PAINTED: u32 = 0x0100_0000;
/// A building with no front: you always see in (`Building::style`).
pub const CUTAWAY: u8 = 9;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ZoneK {
    Station,
    Ghost,
    Depot,
    Tunnel,
    Flood,
}

#[derive(Clone, Debug)]
pub struct Zone {
    pub kind: ZoneK,
    pub x0: i32,
    pub x1: i32,
    pub ceil: i32,
    pub name: String,
}

/// A signboard: the words show while the middle of the board does.
#[derive(Clone, Debug)]
pub struct Board {
    pub at: (i32, i32),
    pub mat: u8,
    pub text: String,
    pub col: u32,
    /// A departure board: its words change.
    pub live: bool,
}

/// A cell on a prison landing. `at` is the middle of the doorway, on the floor.
#[derive(Clone, Copy, Debug)]
pub struct Cell {
    pub at: Vec2,
    pub wing: u8,
    pub occupied: bool,
    /// How open: 0 shut, 1 wide.
    pub open: f32,
    /// Counting down to opening (under 0: not coming).
    pub fuse: f32,
    pub hp: f32,
}

/// A wing's lock box. Wing 255 is the governor's button: every wing.
#[derive(Clone, Copy, Debug)]
pub struct LockBox {
    pub at: Vec2,
    pub wing: u8,
    pub broken: bool,
}

/// A watchtower's searchlight.
#[derive(Clone, Copy, Debug)]
pub struct Search {
    pub at: Vec2,
    pub ang: f32,
    pub phase: f32,
    pub seen: f32,
}

#[derive(Clone, Default)]
pub struct Plan {
    /// Underground from this row down: dark, and the street above it can come in.
    pub under: Option<i32>,
    pub mural: Vec<u32>,
    pub zones: Vec<Zone>,
    pub boards: Vec<Board>,
    /// Where the roof's thin on purpose (escalator shafts): x ranges.
    pub shafts: Vec<(i32, i32)>,
    pub cells: Vec<Cell>,
    pub boxes: Vec<LockBox>,
    pub lights: Vec<Search>,
    /// Wings by name: (x0, x1, name).
    pub wings: Vec<(f32, f32, String)>,
    /// Dressed people: (x, y, kit, xmin, xmax, armed). See `Game::people_the_map`.
    pub cast: Vec<Extra>,
}

/// Somebody with a job here.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Job {
    Inmate,
    Officer,
    Governor,
    TowerGuard,
    Engineer,
}

#[derive(Clone, Copy, Debug)]
pub struct Extra {
    pub job: Job,
    pub x: f32,
    pub y: f32,
    pub xmin: f32,
    pub xmax: f32,
}

impl Plan {
    pub fn zone_at(&self, x: f32) -> Option<&Zone> {
        self.zones.iter().find(|z| x >= z.x0 as f32 && x < z.x1 as f32)
    }
}

impl World {
    /// Is the stair still there (enough of its treads)?
    pub fn stair_ok(&self, i: usize) -> bool {
        let Some(&(a, b)) = self.stairs.get(i) else { return false };
        let n = 12;
        let gone = (1..n).filter(|k| {
            let p = a.lerp(b, *k as f32 / n as f32);
            !(-3..=7).any(|d| self.get(p.x as i32, p.y as i32 + d) == POST)
        });
        gone.count() < 2
    }

    /// The stair to take from feet at `p` to get level with feet at `g`: (which, going up).
    pub fn stair_for(&self, p: Vec2, g: Vec2) -> Option<(usize, bool)> {
        if self.stairs.is_empty() || (g.y - p.y).abs() < 28.0 {
            return None;
        }
        let up = g.y < p.y;
        let mut best: Option<(usize, f32)> = None;
        for (i, &(lo, hi)) in self.stairs.iter().enumerate() {
            let (near, far) = if up { (lo, hi) } else { (hi, lo) };
            if (near.y - p.y).abs() > 14.0 || (far.y - g.y).abs() >= (near.y - g.y).abs() {
                continue;
            }
            let d = (near.x - p.x).abs() + (far.x - g.x).abs() * 0.4;
            if best.map(|b| d < b.1).unwrap_or(true) && self.stair_ok(i) {
                best = Some((i, d));
            }
        }
        best.map(|b| (b.0, up))
    }
}

impl Person {
    /// Where to walk to get to `g`: the end of a stair if it's on another level. Steps onto the
    /// stair when they reach it.
    pub fn via_stairs(&mut self, w: &World, g: Vec2) -> Vec2 {
        let Some((i, up)) = w.stair_for(vec2(self.x, self.y), g + vec2(0.0, 19.0)) else { return g };
        let end = if up { w.stairs[i].0 } else { w.stairs[i].1 };
        if (end.x - self.x).abs() < 6.0 {
            self.ride = Some((i, up, 0.0));
        }
        vec2(end.x + (end.x - self.x).signum() * 60.0, end.y)
    }

    /// Out for a walk and passing a stair: on they get.
    pub fn take_stairs(&mut self, w: &World) {
        for (i, &(lo, hi)) in w.stairs.iter().enumerate() {
            for (end, up) in [(lo, true), (hi, false)] {
                if (end.x - self.x).abs() < 5.0 && (end.y - self.y).abs() < 8.0 && w.stair_ok(i) {
                    self.ride = Some((i, up, 0.0));
                    return;
                }
            }
        }
    }

    /// Running, and there's a way off this level that's further from what they're running from.
    pub fn flee_stairs(&mut self, w: &World) {
        for (i, &(lo, hi)) in w.stairs.iter().enumerate() {
            for (end, far, up) in [(lo, hi, true), (hi, lo, false)] {
                if (end.x - self.x).abs() < 4.0 && (end.y - self.y).abs() < 8.0 && (far.y - self.danger.y).abs() > (end.y - self.danger.y).abs() + 20.0 && w.stair_ok(i) {
                    self.ride = Some((i, up, 0.0));
                    return;
                }
            }
        }
    }

    /// Along the stair, on the treads: if they're gone, down it goes.
    pub fn step_ride(&mut self, w: &World, dt: f32) {
        let Some((i, up, k)) = self.ride else { return };
        let Some(&(lo, hi)) = w.stairs.get(i) else {
            self.ride = None;
            return;
        };
        let (a, b) = if up { (lo, hi) } else { (hi, lo) };
        let hurry = matches!(self.act, Act::Flee | Act::Pursue | Act::Shoot) || self.fight.is_some();
        let speed = if hurry { 88.0 } else { 40.0 } * if self.broken & 3 != 0 { 0.45 } else { 1.0 };
        let len = (b - a).length().max(1.0);
        let k = k + speed * dt / len;
        let p = a.lerp(b, k.min(1.0));
        self.x = p.x;
        self.y = p.y.round();
        self.facing = (b.x - a.x).signum();
        self.phase += dt * speed * 0.16;
        self.vx = self.facing * speed * 0.7;
        // Past the ends there's floor; between them, treads.
        let held = k < 0.06 || k > 0.92 || (-3..=8).any(|d| w.get(p.x as i32, p.y as i32 + d) == POST);
        if !held {
            self.ride = None;
            self.ragdoll = true;
            self.down_t = 0.0;
            return;
        }
        self.ride = if k >= 1.0 { None } else { Some((i, up, k)) };
        let pose = match self.act {
            Act::Flee => Pose::Panic,
            _ if hurry => Pose::Run,
            _ => Pose::Walk,
        };
        self.body.pose(&PoseArgs { root: vec2(self.x, self.y), facing: self.facing, phase: self.phase, pose, aim: vec2(self.facing, 0.0), breathe: 0.0 }, vec2(self.vx, 0.0), false);
    }
}

fn mul(c: u32, k: f32) -> u32 {
    let f = |s: u32| ((((c >> s) & 255) as f32 * k).min(255.0) as u32) << s;
    f(16) | f(8) | f(0)
}

/// Darken or lighten a colour.
pub fn tone(c: u32, k: f32) -> u32 {
    c & GLOW | mul(c & 0xff_ffff, k)
}

impl<'a> Gen<'a> {
    pub(crate) fn mural_on(&mut self) {
        self.w.plan.mural = vec![0; (self.w.w * self.w.h) as usize];
    }

    /// Paint the back wall: `f(x, y)` gives a colour (or it with `GLOW`), or None to leave it.
    pub(crate) fn paint(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, f: impl Fn(i32, i32) -> Option<u32>) {
        for y in y0.max(0)..y1.min(self.w.h) {
            for x in x0.max(0)..x1.min(self.w.w) {
                if let Some(c) = f(x, y) {
                    let i = self.w.idx(x, y);
                    self.w.plan.mural[i] = c | PAINTED;
                    self.w.bg[i] = MURAL;
                }
            }
        }
    }

    pub(crate) fn paint_rect(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: u32) {
        self.paint(x0, y0, x1, y1, |_, _| Some(c));
    }

    /// Words on the wall, `scale` cells to a pixel, centred on `x` with their top at `y`.
    pub(crate) fn write(&mut self, x: i32, y: i32, s: &str, col: u32, scale: i32) {
        let mut cx = x - width_of(s, scale) / 2;
        for chr in s.chars() {
            let g = crate::render::draw::glyph(chr.to_ascii_uppercase());
            for (row, bits) in g.iter().enumerate() {
                for c in 0..3 {
                    if bits & (1 << (2 - c)) != 0 {
                        let (px, py) = (cx + c * scale, y + row as i32 * scale);
                        self.paint_rect(px, py, px + scale, py + scale, col);
                    }
                }
            }
            cx += 4 * scale;
        }
    }

    /// A framed notice, its lines centred. Returns its height.
    pub(crate) fn notice(&mut self, x: i32, y: i32, lines: &[&str], paper: u32, ink: u32) -> i32 {
        let w = lines.iter().map(|l| width_of(l, 1)).max().unwrap_or(0) + 8;
        let h = lines.len() as i32 * 8 + 6;
        let x0 = x - w / 2;
        self.paint_rect(x0 - 1, y - 1, x0 + w + 1, y + h + 1, 0x24262a);
        self.paint(x0, y, x0 + w, y + h, |xx, yy| Some(mul(paper, 0.94 + (hash2(xx, yy, 5) % 10) as f32 / 100.0)));
        for (k, l) in lines.iter().enumerate() {
            self.write(x, y + 4 + k as i32 * 8, l, ink, 1);
        }
        h
    }

    /// A signboard hung or stood on something.
    pub(crate) fn board(&mut self, x: i32, y: i32, text: &str, col: u32, mat: u8, live: bool) {
        let w = if live { 78 } else { width_of(text, 1) + 10 };
        let h = if live { 19 } else { 11 };
        self.rect(x - w / 2, y, x + w / 2, y + h, mat);
        let i0 = x - w / 2;
        for yy in y..y + h {
            for xx in i0..x + w / 2 {
                let i = self.w.idx(xx, yy);
                self.w.shade[i] = if yy == y || yy == y + h - 1 { 100 } else { 124 };
            }
        }
        self.w.plan.boards.push(Board { at: (x, y + if live { 3 } else { 3 }), mat, text: text.into(), col, live });
    }

    /// Stairs from (x, `lo`) up to `hi`, climbing towards `dir`, a tread every four cells. `rail`
    /// paints a balustrade behind them.
    pub(crate) fn stair(&mut self, x: i32, lo: i32, hi: i32, dir: i32, rail: u32) {
        let rise = lo - hi;
        for d in 10..rise {
            let top = lo - (d / 4) * 4;
            let xx = x + d * dir;
            for y in top..(top + 6).min(lo) {
                if y < hi || !self.w.inb(xx, y) {
                    continue;
                }
                self.put_s(xx, y, POST, if y == top { 190 } else if d % 4 == 0 { 70 } else { 110 });
                let i = self.w.idx(xx, y);
                self.w.flags[i] |= F_SLAB | F_TREAD;
            }
            // The rail, painted.
            for k in 6..18 {
                let y = top - 12 + k - 10;
                let i = self.w.idx(xx, y);
                if self.w.bg[i] == MURAL && y > hi - 16 {
                    self.w.plan.mural[i] = PAINTED | if k < 8 { 0x17181c } else { mul(rail, if d % 24 < 2 { 0.55 } else { 0.9 }) };
                }
            }
        }
        self.w.stairs.push((vec2(x as f32, lo as f32), vec2((x + rise * dir) as f32, hi as f32)));
    }

    /// A one-way floor: you jump up through it and drop through it; everyone else stands on it.
    pub(crate) fn slab(&mut self, x0: i32, x1: i32, y: i32, thick: i32, m: u8) {
        self.rect(x0, y, x1, y + thick, m);
        for yy in y..y + thick {
            for x in x0..x1 {
                let i = self.w.idx(x, yy);
                self.w.flags[i] = self.w.flags[i] & !F_TREAD | F_SLAB;
            }
        }
    }

    /// A strip light on two rods from the ceiling at `ceil`.
    pub(crate) fn strip(&mut self, x: i32, ceil: i32, drop: i32) {
        self.rect(x + 3, ceil, x + 4, ceil + drop, POST);
        self.rect(x + 18, ceil, x + 19, ceil + drop, POST);
        self.rect(x, ceil + drop, x + 22, ceil + drop + 2, LAMP);
        self.lamps.push(vec2(x as f32 + 11.0, (ceil + drop) as f32));
    }

    pub(crate) fn cast(&mut self, job: Job, x: f32, y: f32, xmin: f32, xmax: f32) {
        self.w.plan.cast.push(Extra { job, x, y, xmin, xmax });
    }
}

pub fn width_of(s: &str, scale: i32) -> i32 {
    s.chars().count() as i32 * 4 * scale - scale
}
