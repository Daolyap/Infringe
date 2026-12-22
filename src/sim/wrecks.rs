//! Vehicles that crumple, shed parts and throw their occupants out, and driving them.
//!
//! Every vehicle carries a `Damage`: a small lattice of nodes over its side (`Shape`) that blows
//! push in, the parts it has lost, who's aboard, and how close it is to burning. `vehicles.rs`
//! moves the vehicles and calls `press` when a loose one meets the world; `Vehicle::hurt` calls
//! `dent`. Everything that needs people, cars together or you behind a wheel is in `step_wrecks`.

use super::body::{CHEST, HEAD};
use super::game::{Fx, Game, ProjK};
use super::heat::STARS;
use super::mat::*;
use super::people::{Act, How, Role};
use super::player::{Held, Input, PState};
use super::vehicles::{VKind, VState, Vehicle};
use super::world::{Particle, World, PK};
use super::Cue;
use crate::rng::hash2;
use crate::DT;
use macroquad::math::{vec2, Vec2};

/// Lattice nodes along a vehicle and up it.
pub const NX: usize = 9;
pub const NY: usize = 4;

/// A stop harder than this (cells a second, all at once) puts the driver through the glass.
pub const EJECT_V: f32 = 230.0;

/// What can come off, as bits of `Damage::off`.
pub const BONNET: u16 = 1;
pub const BOOT: u16 = 2;
pub const DOOR: u16 = 4;
pub const BUMPER_F: u16 = 8;
pub const BUMPER_R: u16 = 16;
pub const WHEEL_F: u16 = 32;
pub const WHEEL_R: u16 = 64;
/// Glass: the windscreen, the sides, the back.
pub const SCREEN: u16 = 128;
pub const SIDES: u16 = 256;
pub const REAR: u16 = 512;
pub const GLASSES: u16 = SCREEN | SIDES | REAR;
/// How far along the wheels sit (a fraction of the half-length).
pub const HUB: f32 = 0.62;

const NO_GRID: Vec2 = Vec2::ZERO;

/// How far each lattice node has been pushed, in the vehicle's own frame (x to the nose, y up).
#[derive(Clone)]
pub struct Shape {
    pub d: [Vec2; NX * NY],
    /// The furthest any node has gone.
    pub worst: f32,
}

#[derive(Clone)]
pub struct Damage {
    pub id: u32,
    pub shape: Shape,
    pub off: u16,
    /// Parts that broke off this tick, waiting to become bodies.
    shed: u16,
    /// People aboard, still in their seats (the first is the driver).
    pub crew: u8,
    /// Left at the kerb: traffic goes round it.
    pub parked: bool,
    /// Hit something: it isn't driving any further.
    pub crashed: bool,
    /// Nobody's braking (you bailed out of it): it rolls on.
    pub coast: bool,
    /// Told to brake this tick (something's in the way), and how long the driver has seen it.
    pub brake: bool,
    notice: f32,
    /// How long they've waited for someone standing in the road.
    patience: f32,
    /// Speed lost in crashes this tick: enough and people leave through the glass.
    pub jolt: Vec2,
    /// Where the next blow lands (else it's the side the blow came from).
    pub hit_at: Option<Vec2>,
    /// Full health, and a fuse: seconds until it goes up (set by a blast next to it).
    pub max_hp: f32,
    pub fuse: f32,
    /// Blood up the front (0-1).
    pub blood: f32,
    /// Wheel angle, the nose's pitch under power and braking, and the turn-round (1 to 0).
    pub spin: f32,
    pub pitch: f32,
    pub turn: f32,
    /// Seconds stopped after a crash (or held up): when they climb out.
    out_t: f32,
    /// Just hit something (seconds left).
    pub(super) cd: f32,
    air: bool,
}

impl Default for Damage {
    fn default() -> Self {
        Damage { id: 0, shape: Shape { d: [Vec2::ZERO; NX * NY], worst: 0.0 }, off: 0, shed: 0, crew: 0, parked: false, crashed: false, coast: false, brake: false, notice: 0.0, patience: 0.0, jolt: Vec2::ZERO, hit_at: None, max_hp: 1.0, fuse: 0.0, blood: 0.0, spin: 0.0, pitch: 0.0, turn: 0.0, out_t: 0.0, cd: 0.0, air: false }
    }
}

impl Damage {
    pub fn new(id: u32, kind: VKind, hp: f32) -> Damage {
        let r = hash2(id as i32, 5, 0xCA6);
        let crew = match kind {
            VKind::Car => 1 + (r % 10 < 3) as u8,
            VKind::Van | VKind::Police | VKind::Armed | VKind::Decon => 1,
            VKind::Truck => 2,
            VKind::Coach => 10,
            _ => 0,
        };
        Damage { id, crew, max_hp: hp, ..Default::default() }
    }

    /// On fire under the bonnet: not long now.
    pub fn burning(&self, hp: f32) -> bool {
        self.fuse > 0.0 || hp < self.max_hp * 0.22
    }
}

impl VKind {
    /// Ordinary wheels on the road: what crumples by the lattice, crashes into others and can be driven.
    pub fn road(self) -> bool {
        !matches!(self, VKind::Heli | VKind::Jet | VKind::Tank)
    }

    /// How far it gives: a car a lot, a truck barely.
    pub fn soft(self) -> f32 {
        match self {
            VKind::Car => 1.0,
            VKind::Police => 0.9,
            VKind::Van => 0.75,
            VKind::Coach => 0.55,
            VKind::Truck | VKind::Armed => 0.32,
            VKind::Decon => 0.24,
            VKind::Tank => 0.08,
            VKind::Heli | VKind::Jet => 0.0,
        }
    }

    pub fn wheel_r(self) -> f32 {
        match self {
            VKind::Car | VKind::Police => 4.6,
            VKind::Van => 5.0,
            _ => 5.8,
        }
    }

    /// Top speed and acceleration with you driving.
    fn pace(self) -> (f32, f32) {
        match self {
            VKind::Police => (560.0, 520.0),
            VKind::Van => (400.0, 330.0),
            VKind::Armed => (410.0, 330.0),
            VKind::Truck => (330.0, 230.0),
            VKind::Decon => (370.0, 260.0),
            VKind::Coach => (310.0, 180.0),
            _ => (490.0, 440.0),
        }
    }

    /// (part, where it's fixed as fractions of half-length and height, how far that must bend).
    fn fixings(self) -> &'static [(u16, f32, f32, f32)] {
        const CAR: [(u16, f32, f32, f32); 10] = [
            (SCREEN, 0.3, 0.8, 1.6),
            (SIDES, -0.1, 0.8, 2.4),
            (REAR, -0.55, 0.8, 1.6),
            (BUMPER_F, 1.0, 0.25, 3.0),
            (BUMPER_R, -1.0, 0.25, 3.0),
            (BONNET, 0.7, 0.55, 5.0),
            (BOOT, -0.8, 0.55, 5.0),
            (DOOR, 0.05, 0.4, 4.6),
            (WHEEL_F, HUB, 0.15, 6.5),
            (WHEEL_R, -HUB, 0.15, 6.5),
        ];
        const BOX: [(u16, f32, f32, f32); 7] = [
            (SCREEN, 0.8, 0.7, 1.2),
            (SIDES, 0.4, 0.75, 1.8),
            (BUMPER_F, 1.0, 0.2, 2.2),
            (BUMPER_R, -1.0, 0.2, 2.2),
            (DOOR, 0.45, 0.45, 3.6),
            (WHEEL_F, HUB, 0.15, 5.0),
            (WHEEL_R, -HUB, 0.15, 5.0),
        ];
        match self {
            VKind::Car | VKind::Police => &CAR,
            VKind::Heli | VKind::Jet | VKind::Tank => &[],
            _ => &BOX,
        }
    }
}

/// How hard a hit at `speed` bends metal: the depth in cells on an ordinary car.
fn force(speed: f32) -> f32 {
    ((speed - 50.0) / 26.0).clamp(0.0, 24.0)
}

impl Vehicle {
    pub fn mass(&self) -> f32 {
        match self.kind {
            VKind::Car => 0.92,
            VKind::Police => 1.02,
            VKind::Van => 1.68,
            VKind::Armed => 1.81,
            _ => self.w * self.h / 800.0,
        }
    }

    /// Left at the kerb with nobody in it.
    pub fn park(&mut self) {
        self.state = VState::Stop;
        self.cruise = 0.0;
        self.vel = Vec2::ZERO;
        self.dmg.crew = 0;
        self.dmg.parked = true;
    }

    /// World point to the vehicle's own frame: x towards the nose from the middle, y up from the bottom.
    pub fn to_local(&self, p: Vec2) -> Vec2 {
        let d = p - self.center();
        let (s, c) = (-self.ang).sin_cos();
        vec2((d.x * c - d.y * s) * self.facing, self.h * 0.5 - (d.x * s + d.y * c))
    }

    pub fn dir_local(&self, d: Vec2) -> Vec2 {
        let (s, c) = (-self.ang).sin_cos();
        vec2((d.x * c - d.y * s) * self.facing, -(d.x * s + d.y * c))
    }

    pub fn to_world(&self, l: Vec2) -> Vec2 {
        let (s, c) = self.ang.sin_cos();
        let (x, y) = (l.x * self.facing, self.h * 0.5 - l.y);
        self.center() + vec2(x * c - y * s, x * s + y * c)
    }

    fn rest(&self, i: usize, j: usize) -> Vec2 {
        vec2(self.w * (i as f32 / (NX - 1) as f32 - 0.5), self.h * j as f32 / (NY - 1) as f32)
    }

    /// Where a point of the undamaged body is now, in the vehicle's frame.
    pub fn bent(&self, l: Vec2) -> Vec2 {
        l + self.give(l)
    }

    /// How far the metal at a point of the body has moved.
    pub fn give(&self, l: Vec2) -> Vec2 {
        if self.dmg.shape.worst < 0.05 {
            return NO_GRID;
        }
        let u = ((l.x / self.w + 0.5) * (NX - 1) as f32).clamp(0.0, (NX - 1) as f32 - 0.001);
        let v = (l.y / self.h * (NY - 1) as f32).clamp(0.0, (NY - 1) as f32 - 0.001);
        let (i, j) = (u as usize, v as usize);
        let (fu, fv) = (u.fract(), v.fract());
        let d = &self.dmg.shape.d;
        let at = |i: usize, j: usize| d[j * NX + i];
        at(i, j).lerp(at(i + 1, j), fu).lerp(at(i, j + 1).lerp(at(i + 1, j + 1), fu), fv)
    }

    /// Push the body in: `at` are the points of contact and `dir` the way they went (world),
    /// `f` how hard (see `force`).
    pub fn crumple(&mut self, at: &[Vec2], dir: Vec2, f: f32) {
        let depth = f * self.kind.soft();
        if depth < 0.12 || at.is_empty() || self.kind.flies() {
            return;
        }
        let d = self.dir_local(dir).normalize_or(vec2(0.0, -1.0));
        let pts: Vec<Vec2> = at.iter().map(|p| self.to_local(*p)).collect();
        let r = 9.0 + depth * 1.3;
        let id = self.dmg.id as i32;
        for j in 0..NY {
            for i in 0..NX {
                let n = j * NX + i;
                let p = self.rest(i, j) + self.dmg.shape.d[n];
                let near = pts.iter().map(|q| (*q - p).length()).fold(f32::MAX, f32::min);
                let k = (1.0 - near / r).max(0.0);
                if k <= 0.0 {
                    continue;
                }
                let k = k.sqrt();
                // Sheet metal: it folds unevenly, and what's pushed in comes up somewhere.
                let rough = 0.72 + (hash2(id * 131 + n as i32, 9, 4) % 100) as f32 * 0.0056;
                let mut mv = d * depth * k * rough;
                if d.x.abs() > 0.6 {
                    mv.y += depth * 0.3 * k * if (i + j) % 2 == 0 { 1.0 } else { 0.35 } * (0.2 + 0.27 * j as f32);
                } else {
                    mv.x += (p.x - pts[0].x).signum() * depth * 0.14 * k;
                }
                self.dmg.shape.d[n] += mv;
            }
        }
        self.straighten(d);
        // What was fixed there comes off.
        let hang = self.dmg.off | self.dmg.shed;
        for (part, x, y, limit) in self.kind.fixings() {
            if hang & part == 0 && self.give(vec2(x * self.w * 0.5, y * self.h)).length() > *limit {
                self.dmg.shed |= part;
            }
        }
    }

    /// Keep the lattice from folding through itself, and note the worst of it.
    fn straighten(&mut self, d: Vec2) {
        let (w, h) = (self.w, self.h);
        let (gx, gy) = (w / (NX - 1) as f32 * 0.32, h / (NY - 1) as f32 * 0.32);
        let mut p = [Vec2::ZERO; NX * NY];
        for j in 0..NY {
            for i in 0..NX {
                let n = j * NX + i;
                let q = self.dmg.shape.d[n];
                p[n] = self.rest(i, j) + vec2(q.x.clamp(-w * 0.44, w * 0.44), q.y.clamp(-h * 0.7, h * 0.4));
                // It gets shorter, never longer.
                p[n].x = p[n].x.clamp(-w * 0.5 - 1.0 + i as f32 * gx, w * 0.5 + 1.0 - (NX - 1 - i) as f32 * gx);
            }
        }
        for j in 0..NY {
            if d.x < 0.0 {
                for i in (0..NX - 1).rev() {
                    p[j * NX + i].x = p[j * NX + i].x.min(p[j * NX + i + 1].x - gx);
                }
            } else {
                for i in 1..NX {
                    p[j * NX + i].x = p[j * NX + i].x.max(p[j * NX + i - 1].x + gx);
                }
            }
        }
        for i in 0..NX {
            if d.y < 0.0 {
                for j in (0..NY - 1).rev() {
                    p[j * NX + i].y = p[j * NX + i].y.min(p[(j + 1) * NX + i].y - gy);
                }
            }
            p[i].y = p[i].y.max(-0.5);
            for j in 1..NY {
                p[j * NX + i].y = p[j * NX + i].y.max(p[(j - 1) * NX + i].y + gy);
            }
        }
        let mut worst = 0.0f32;
        for j in 0..NY {
            for i in 0..NX {
                let n = j * NX + i;
                self.dmg.shape.d[n] = p[n] - self.rest(i, j);
                worst = worst.max(self.dmg.shape.d[n].length());
            }
        }
        self.dmg.shape.worst = worst;
    }

    /// A blow: bent where it landed, or on the side it came from.
    pub(super) fn dent(&mut self, dmg: f32, imp: Vec2) {
        let hit = self.dmg.hit_at.take();
        let f = (imp.length() / 95.0 + dmg / 16.0).min(20.0);
        if f < 0.4 {
            return;
        }
        let dir = imp.normalize_or(vec2(0.0, 1.0));
        let half = vec2(self.w * 0.5, self.h * 0.5);
        let c = self.center();
        let at = match hit {
            Some(p) => {
                // Back along the blow to the outside of the body.
                let q = (p - c).clamp(-half, half);
                c + if dir.x.abs() * half.y > dir.y.abs() * half.x { vec2(-dir.x.signum() * half.x, q.y) } else { vec2(q.x, -dir.y.signum() * half.y) }
            }
            None if imp.length() < 30.0 => return,
            None => c - vec2(dir.x * half.x, dir.y * half.y),
        };
        self.crumple(&[at], dir, f);
    }

    /// Flattened from above at `x` (a dive, a slam).
    pub fn flatten(&mut self, x: f32, f: f32) {
        let l = self.to_local(vec2(x, self.center().y));
        let x = l.x.clamp(-self.w * 0.4, self.w * 0.4);
        let top = [-7.0, 0.0, 7.0].map(|k| self.to_world(vec2(x + k, self.h)));
        self.crumple(&top, vec2(0.0, 1.0), f);
    }

    /// A loose vehicle met the world at `p`: whatever's touching pushes in, so a kerb, a post and
    /// a flat wall each leave their own mark.
    pub(super) fn press(&mut self, w: &World, p: Vec2, vel: Vec2) {
        let (sx, sy) = (vel.x.signum(), vel.y.signum());
        let (mut side, mut flat) = (Vec::new(), Vec::new());
        for j in 0..NY {
            for i in 0..NX {
                if i > 0 && i < NX - 1 && j > 0 && j < NY - 1 {
                    continue;
                }
                let q = self.to_world(self.bent(self.rest(i, j)));
                // Sliding along the road isn't running into it: look a little above the ground.
                let a = q + vec2(sx * 4.0, -4.0);
                if w.walk_blocked(a.x as i32, a.y as i32) || post_at(w, a) {
                    side.push(q);
                }
                if w.walk_blocked(q.x as i32, (q.y + sy * 4.0) as i32) {
                    flat.push(q);
                }
            }
        }
        if side.is_empty() && flat.is_empty() {
            if vel.x.abs() > vel.y.abs() { side.push(p) } else { flat.push(p) }
        }
        self.crumple(&side, vec2(-sx, 0.0), force(vel.x.abs()));
        self.crumple(&flat, vec2(0.0, -sy), force(vel.y.abs()));
    }

    /// Bent round something upright it ran into (you, a post): between two heights at `x`.
    pub fn wrap(&mut self, x: f32, y0: f32, y1: f32, dir: Vec2, speed: f32) {
        let at: Vec<Vec2> = (0..5).map(|k| vec2(x, y0 + (y1 - y0) * k as f32 / 4.0)).collect();
        self.crumple(&at, dir, force(speed));
    }

    /// A blast next to it doesn't set it off at once: it burns, then it goes, so a line of cars
    /// goes up one after another.
    pub fn cook(&mut self, after: f32) {
        if self.hp <= 0.0 && !self.exploded && self.kind.road() {
            self.hp = 1.0;
            if self.dmg.fuse <= 0.0 {
                self.dmg.fuse = after;
            }
        }
    }

    /// How far its underside is off the ground at one end (-0.5 to 0.5): a wheel gone and it sits
    /// on the sill.
    pub(super) fn belly(&self, x: f32) -> f32 {
        let off = if x > 0.1 { WHEEL_F } else if x < -0.1 { WHEEL_R } else { 0 };
        if self.kind.road() && (off == 0 || self.dmg.off & off != 0) { 3.0 } else { 0.0 }
    }

    /// How squashed the cabin is: past about 4 nobody's getting out of it.
    pub fn cabin(&self) -> f32 {
        let x = if matches!(self.kind, VKind::Car | VKind::Police) { 0.0 } else { self.w * 0.3 };
        self.give(vec2(x, self.h * 0.85)).length()
    }

    /// Can you get in it?
    pub fn drivable(&self) -> bool {
        self.kind.road() && !self.exploded && !self.gone && matches!(self.state, VState::Drive | VState::Stop | VState::Wreck) && self.ang.cos() > 0.8 && self.dmg.off & (WHEEL_F | WHEEL_R) != WHEEL_F | WHEEL_R && !self.dmg.burning(self.hp)
    }

    fn wheels(&self) -> f32 {
        2.0 - (self.dmg.off & WHEEL_F != 0) as u8 as f32 - (self.dmg.off & WHEEL_R != 0) as u8 as f32
    }
}

fn post_at(w: &World, p: Vec2) -> bool {
    matches!(w.get(p.x as i32, p.y as i32), POST | TRUNK)
}

/// The upright a loose vehicle has run into, if any (walkers pass these; two tons of metal doesn't).
pub(super) fn upright(w: &World, p: Vec2) -> bool {
    post_at(w, p) && post_at(w, p - vec2(0.0, 5.0)) && post_at(w, p + vec2(0.0, 5.0))
}

// ------------------------------------------------------------------ parts

/// Something that came off a vehicle.
#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub kind: u16,
    pub pos: Vec2,
    pub vel: Vec2,
    pub ang: f32,
    pub av: f32,
    /// Half its length (or the wheel's radius).
    pub r: f32,
    pub col: u32,
    pub still: f32,
    pub by: bool,
    pub hot: f32,
    hit: u32,
}

pub const MAX_PARTS: usize = 60;

impl Part {
    pub fn wheel(&self) -> bool {
        self.kind & (WHEEL_F | WHEEL_R) != 0
    }
    pub fn asleep(&self) -> bool {
        self.still > 0.6
    }

    /// Returns the speed of a hard bounce, if there was one.
    fn step(&mut self, w: &World, dt: f32) -> f32 {
        let low = if self.wheel() { self.r } else { 1.5 };
        if self.asleep() {
            if w.body_blocked(self.pos.x as i32, (self.pos.y + low + 1.0) as i32) {
                return 0.0;
            }
            self.still = 0.0;
        }
        self.hot = (self.hot - dt).max(0.0);
        self.vel.y += 1100.0 * w.grav_at(self.pos.y) * dt;
        self.ang += self.av * dt;
        let mut bang = 0.0f32;
        let n = (self.vel.length() * dt / 3.0).ceil().max(1.0);
        let st = self.vel * dt / n;
        for _ in 0..n as i32 {
            let nx = self.pos + vec2(st.x, 0.0);
            let side = nx.x + st.x.signum() * low;
            if w.walk_blocked(side as i32, (nx.y - 1.0) as i32) {
                // A wheel climbs a small step; anything else bounces off.
                if self.wheel() && !w.walk_blocked(side as i32, (nx.y - 3.0) as i32) {
                    self.pos.y -= 2.0;
                } else {
                    bang = bang.max(self.vel.x.abs());
                    self.vel.x *= -0.4;
                    self.av *= -0.5;
                    break;
                }
            } else {
                self.pos = nx;
            }
            let ny = self.pos + vec2(0.0, st.y);
            let edge = ny.y + if st.y > 0.0 { low } else { -low };
            if w.walk_blocked(ny.x as i32, edge as i32) {
                bang = bang.max(self.vel.y.abs());
                self.vel.y *= if self.wheel() { -0.5 } else { -0.32 };
                if self.wheel() {
                    self.vel.x *= 0.995;
                    self.av = self.vel.x / self.r;
                } else {
                    self.vel.x *= 0.8;
                    self.av *= 0.6;
                    let flat = (self.ang / std::f32::consts::PI).round() * std::f32::consts::PI;
                    self.ang += (flat - self.ang) * 0.35;
                }
                break;
            }
            self.pos = ny;
        }
        if self.vel.length() < 26.0 {
            self.still += dt;
            if self.wheel() && self.still > 0.4 {
                // Over on its side.
                self.vel.x = 0.0;
            }
        } else {
            self.still = 0.0;
        }
        if self.wheel() {
            self.vel.x *= 1.0 - 0.35 * dt;
        }
        bang
    }
}

// ------------------------------------------------------------------ state

/// State for one descent (`Game::wrecks`).
#[derive(Clone, Default)]
pub struct Wrecks {
    pub parts: Vec<Part>,
    /// The vehicle you're driving (`Damage::id`).
    pub drive: Option<u32>,
    /// How hard the tyres are sliding (0-1) and how hard the engine's working.
    pub skid: f32,
    pub load: f32,
    /// Who's just been run over, so nobody's hit twice by one pass: (person, seconds left).
    recent: Vec<(u32, f32)>,
    /// Collisions so far (tests and the pile-up tip read it).
    pub crashes: u32,
    horn_t: f32,
    skid_t: f32,
}

const SHOUTS: [&str; 12] = ["MY NO CLAIMS!", "I'VE HAD IT A WEEK!", "THAT'S A COMPANY CAR", "DID ANYONE SEE THAT?", "I ONLY JUST TAXED IT", "OH, BRILLIANT.", "WHO PARKS LIKE THAT", "IT'S NOT EVEN MINE", "I WANT YOUR DETAILS", "NOT THE GOOD CAR", "I HAD RIGHT OF WAY", "MY SHOPPING'S IN THERE"];
const ROBBED: [&str; 5] = ["OI!", "THAT'S MY CAR!", "MY MUM'S IN THE GLOVEBOX!", "I'VE GOT A DASHCAM!", "IT PULLS TO THE LEFT!"];

impl Game {
    /// The vehicle you're behind the wheel of.
    pub fn driving(&self) -> Option<usize> {
        let id = self.wrecks.drive?;
        self.vehicles.list.iter().position(|v| v.dmg.id == id && !v.gone)
    }

    /// For the engine note: revs (0-1) and load, while you're driving.
    pub fn engine(&self) -> Option<(f32, f32)> {
        let v = &self.vehicles.list[self.driving()?];
        let (top, _) = v.kind.pace();
        let s = v.vel.x.abs() / top;
        // Four gears: the revs climb and drop back.
        let g = (s * 4.0).min(3.99);
        let rev = if g < 1.0 { 0.12 + 0.75 * g } else { 0.45 + 0.42 * g.fract() };
        Some((rev.max(self.wrecks.load * 0.55), self.wrecks.load))
    }

    /// The car E would get you into: beside you, stopped or slow.
    pub fn near_car(&self) -> Option<usize> {
        let p = &self.player;
        if !p.disguised || !p.alive() || p.held != Held::None || p.flying || p.busy() || self.wrecks.drive.is_some() || self.extract.is_some() {
            return None;
        }
        let at = p.m.pos;
        let mut best = None;
        for (i, v) in self.vehicles.list.iter().enumerate() {
            let d = (v.pos.x - at.x).abs();
            if v.drivable() && v.vel.length() < 130.0 && d < v.w * 0.5 + 9.0 && (v.pos.y - at.y).abs() < 16.0 && best.map(|(_, b)| d < b).unwrap_or(true) {
                best = Some((i, d));
            }
        }
        best.map(|b| b.0)
    }

    /// E: into the car beside you, or out of the one you're in. True if it did something.
    pub(crate) fn use_car(&mut self) -> bool {
        if self.wrecks.drive.is_some() {
            self.leave_car();
            return true;
        }
        let Some(vi) = self.near_car() else { return false };
        self.take_car(vi);
        true
    }

    fn take_car(&mut self, vi: usize) {
        let seen = self.watched();
        let v = &mut self.vehicles.list[vi];
        let crew = std::mem::take(&mut v.dmg.crew);
        v.unloaded = true;
        v.state = VState::Driven;
        v.goal = f32::NAN;
        v.siren = false;
        v.by_player = true;
        v.ang = 0.0;
        let d = &mut v.dmg;
        (d.crashed, d.coast, d.brake, d.air, d.parked) = (false, false, false, false, false);
        let (at, id, kind, facing) = (v.pos, v.dmg.id, v.kind, v.facing);
        self.wrecks.drive = Some(id);
        self.player.m.vel = Vec2::ZERO;
        self.cues.push(Cue::CarHit(at));
        // Whoever was driving isn't any more.
        for k in 0..crew.min(4) {
            let i = self.rider(kind, id, k, at + vec2(-facing * (4.0 + 12.0 * k as f32), 0.0));
            let p = &mut self.people.list[i];
            p.fear = 2.6;
            p.danger = at;
            if k == 0 {
                p.ragdoll = true;
                p.by_player = true;
                throw(p, vec2(-facing * 150.0, -190.0));
                let (h, f) = (p.head(), p.female);
                self.cues.push(Cue::Pain(h, f));
                self.bonus_text(at - vec2(0.0, 36.0), ROBBED[id as usize % ROBBED.len()], 0xe8e4d8);
            }
        }
        if crew > 0 && seen {
            self.describe();
            self.exposed_t = self.exposed_t.max(8.0);
            let c = self.player.chest();
            self.heat.add(10.0, c);
            self.heat.seen(c);
        }
        self.tip(super::game::tip::DRIVE, "A borrowed car. A and D drive it, S stops it. Hold SHIFT to put it through the buildings. H and you come out through the roof.");
    }

    /// Out of the door. Fast, you roll clear and it goes on without you.
    fn leave_car(&mut self) {
        let Some(vi) = self.driving() else {
            self.wrecks.drive = None;
            return;
        };
        self.wrecks.drive = None;
        let v = &mut self.vehicles.list[vi];
        let fast = v.vel.x.abs() > 150.0;
        if v.state == VState::Driven {
            v.state = if v.dmg.air { VState::Loose } else { VState::Stop };
        }
        v.cruise = 0.0;
        v.dmg.coast = fast;
        v.dmg.crashed = fast;
        v.dmg.parked = !fast;
        let (at, vel) = (v.pos, v.vel);
        self.player.m.pos = at - vec2(0.0, 1.0);
        if let Some(p) = self.player.m.free_spot(&self.world) {
            self.player.m.pos = p;
        }
        self.player.m.vel = if fast { vec2(vel.x * 0.55, -300.0) } else { Vec2::ZERO };
        self.player.iframes = 0.4;
        self.cues.push(if fast { Cue::Whoosh(at) } else { Cue::CarHit(at) });
    }

    /// The disguise dropped at the wheel: up through the roof.
    fn burst_out(&mut self, vi: usize) {
        self.wrecks.drive = None;
        let v = &mut self.vehicles.list[vi];
        let (at, vel) = (v.pos, v.vel);
        let seat = v.to_world(vec2(0.0, v.h * 0.9));
        v.crumple(&[seat], vec2(0.0, -1.0), 9.0);
        v.dmg.shed |= (GLASSES | DOOR | BONNET) & !v.dmg.off;
        v.state = VState::Stop;
        v.cruise = 0.0;
        v.dmg.crashed = true;
        v.dmg.coast = true;
        v.hp -= v.dmg.max_hp * 0.4;
        self.player.m.pos = at - vec2(0.0, v.h + 2.0);
        if let Some(p) = self.player.m.free_spot(&self.world) {
            self.player.m.pos = p;
        }
        self.player.m.vel = vec2(vel.x * 0.6, -520.0);
        self.player.iframes = 0.5;
        self.cues.push(Cue::Smash(at, 1.0));
        self.cues.push(Cue::Glass(at));
        self.shake(0.5);
        self.stop(0.06);
        self.fx.push(Fx::Ring { at: seat, r: 4.0, max: 70.0, t: 0.3, col: 0x40e0c8 });
        self.bonus_text(at - vec2(0.0, 40.0), "SUNROOF", 0xffd060);
        self.incident(at, 2.0);
    }

    /// Someone out of a vehicle, on their feet at `at`.
    fn rider(&mut self, kind: VKind, id: u32, seat: u8, at: Vec2) -> usize {
        let role = match kind {
            VKind::Police => Role::Police,
            VKind::Armed | VKind::Decon => Role::Armed,
            VKind::Truck => Role::Soldier,
            _ => Role::Civ,
        };
        let i = self.people.spawn(role, at.x, at.y);
        let (hair, skin, shirt) = looks(id, seat);
        let xmax = self.road.1 - 30.0;
        let p = &mut self.people.list[i];
        p.skin = skin;
        if role == Role::Civ {
            p.hair = hair;
            p.shirt = shirt;
        } else {
            p.act = Act::Pursue;
            p.ammo = 12;
        }
        p.xmin = 30.0;
        p.xmax = xmax;
        i
    }

    /// Out through the glass, still doing the speed the car was.
    fn eject(&mut self, vi: usize, seat: u8, vel: Vec2, jolt: f32) {
        let v = &mut self.vehicles.list[vi];
        let fwd = v.dir_local(vel).x;
        let (x, glass) = if fwd > 60.0 { (0.42, SCREEN) } else if fwd < -60.0 { (-0.5, REAR) } else { (0.0, SIDES) };
        let at = v.to_world(vec2(x * v.w * 0.5 + seat as f32 * 3.0, v.h * 0.85));
        v.dmg.shed |= glass & !v.dmg.off;
        v.dmg.crew = v.dmg.crew.saturating_sub(1);
        v.dmg.blood = (v.dmg.blood + 0.2).min(1.0);
        let (kind, id, by) = (v.kind, v.dmg.id, v.by_player);
        let i = self.rider(kind, id, seat, at + vec2(0.0, 14.0));
        let dir = vel.normalize_or(vec2(1.0, 0.0));
        {
            let p = &mut self.people.list[i];
            p.ragdoll = true;
            p.by_player = by;
            // Head first.
            let c = p.body.p[CHEST];
            let turn = Vec2::from_angle(dir.x.signum() * 1.35);
            for q in p.body.p.iter_mut() {
                *q = c + (*q - c).rotate(turn);
            }
            throw(p, vel * 0.92 + vec2(0.0, -70.0 - 0.18 * jolt));
        }
        self.people.method = How::Seatbelt;
        let mut cues = std::mem::take(&mut self.cues);
        let head = self.people.list[i].body.p[HEAD];
        self.people.hurt(i, head, dir * 40.0, ((jolt - 140.0) * 0.11).clamp(8.0, 58.0), &mut self.world, &mut cues, by);
        self.people.list[i].how = How::Seatbelt;
        cues.push(Cue::Glass(at));
        cues.push(Cue::Scream(at, self.people.list[i].female));
        self.cues = cues;
        self.world.spray_blood(at, dir, 12, 200.0);
        // Clear of their own car's wreckage.
        let id = self.people.list[i].id;
        self.wrecks.recent.push((id, 0.7));
        if by {
            self.bonus_text(at - vec2(0.0, 24.0), "NO SEATBELT", 0xffc060);
            self.style.add_bonus(20.0);
        }
    }

    /// It's gone up with people still in it (a coach's load is thrown by `coach_burst`).
    pub(crate) fn crew_burnt(&mut self, at: Vec2, coach: bool) -> usize {
        let Some(vi) = (0..self.vehicles.list.len()).filter(|i| self.vehicles.list[*i].exploded).min_by(|a, b| {
            let d = |i: usize| (self.vehicles.list[i].center() - at).length_squared();
            d(*a).total_cmp(&d(*b))
        }) else {
            return 0;
        };
        let v = &mut self.vehicles.list[vi];
        let crew = std::mem::take(&mut v.dmg.crew);
        let (kind, id, by, vel) = (v.kind, v.dmg.id, v.by_player, v.vel);
        let all = v.kind.fixings().iter().fold(0, |a, f| a | f.0);
        v.dmg.shed |= all & !v.dmg.off;
        v.crumple(&[at + vec2(0.0, 6.0)], vec2(0.0, -1.0), 5.0);
        if !coach {
            let mut cues = std::mem::take(&mut self.cues);
            self.people.method = How::Fire;
            for k in 0..crew.min(3) {
                let i = self.rider(kind, id, k, at + vec2(k as f32 * 8.0 - 4.0, 8.0));
                let up = vec2(vel.x * 0.5 + self.rng.sym() * 160.0, -240.0 - 160.0 * self.rng.f());
                let p = &mut self.people.list[i];
                p.ragdoll = true;
                p.char_k = 0.9;
                p.burning = 4.0;
                self.people.hurt(i, at, up, 95.0, &mut self.world, &mut cues, by);
            }
            self.cues = cues;
        }
        crew as usize
    }

    /// Someone saw what your car just did.
    fn hit_and_run(&mut self, at: Vec2, sev: f32) {
        self.violence_t = 3.0;
        let c = self.player.chest();
        self.people.alarm(&self.world, at, 260.0, 1.3);
        if self.watched() {
            self.describe();
            self.exposed_t = self.exposed_t.max(10.0);
            if self.heat.points < STARS[2] {
                self.heat.add(sev, c);
            }
            self.heat.seen(c);
            self.news_once("hitrun", "HIT AND RUN: POLICE SEEK DRIVER 'WHO DID NOT INDICATE'");
        }
    }

    fn sparks_off(&mut self, at: Vec2, n: usize, v: Vec2) {
        for _ in 0..n {
            let q = v * self.rng.f() + vec2(self.rng.sym() * 110.0, -self.rng.f() * 130.0);
            self.world.parts_push(Particle { x: at.x, y: at.y, vx: q.x, vy: q.y, col: 0xffd890, kind: PK::Spark, mat: AIR, life: 0.25, size: 1 });
        }
    }

    /// Once a tick, after the vehicles and before the world. `dt` is world time (slowed by QTEs).
    pub(crate) fn step_wrecks(&mut self, inp: &Input, dt: f32) {
        self.wrecks.horn_t -= dt;
        for r in self.wrecks.recent.iter_mut() {
            r.1 -= dt;
        }
        self.wrecks.recent.retain(|r| r.1 > 0.0);
        self.step_driving(inp, dt);
        self.step_collisions(dt);
        self.step_crews(dt);
        self.step_loose_parts(dt);
    }

    // -------------------------------------------------------- vehicles together

    /// What a driver sees, and what runs into what.
    fn step_collisions(&mut self, dt: f32) {
        let cam = self.cam.x;
        let ids: Vec<usize> = (0..self.vehicles.list.len())
            .filter(|i| {
                let v = &self.vehicles.list[*i];
                !v.gone && v.state != VState::Held && (!v.kind.flies() || v.state == VState::Loose) && (v.pos.x - cam).abs() < 1300.0
            })
            .collect();
        let you = self.player.m.pos;
        let on_foot = self.player.disguised && self.player.alive() && self.wrecks.drive.is_none() && self.player.m.on_ground;
        for &a in ids.iter() {
            let v = &self.vehicles.list[a];
            let drives = v.state == VState::Drive || v.state == VState::Stop;
            let careful = matches!(v.kind, VKind::Car | VKind::Van | VKind::Police | VKind::Armed);
            if !drives || !careful || v.dmg.crew == 0 || v.dmg.crashed || v.cruise == 0.0 {
                let v = &mut self.vehicles.list[a];
                v.dmg.brake = false;
                continue;
            }
            let s = v.vel.x * v.facing;
            let sight = 24.0 + s.max(0.0) * 0.95;
            let civil = matches!(v.kind, VKind::Car | VKind::Van);
            let mut see = false;
            for &b in ids.iter() {
                let o = &self.vehicles.list[b];
                if a == b || (o.pos.y - v.pos.y).abs() > 18.0 {
                    continue;
                }
                let wreck = matches!(o.state, VState::Loose | VState::Wreck | VState::Driven) || o.dmg.crashed || o.dmg.crew == 0 && !o.dmg.parked;
                let ahead = civil && !o.dmg.parked && o.facing == v.facing && matches!(o.state, VState::Drive | VState::Stop);
                if !(wreck || ahead) {
                    continue;
                }
                let gap = (o.pos.x - v.pos.x) * v.facing - (v.w + o.w) * 0.5;
                let closing = s - o.vel.x * v.facing;
                if gap > -14.0 && gap < sight && (o.pos.x - v.pos.x) * v.facing > 0.0 && (closing > 8.0 || gap < 9.0) {
                    see = true;
                    break;
                }
            }
            // Someone (it's you) standing in the road: they stop, for a bit. It's a polite town.
            let waits = civil && on_foot && {
                let gap = (you.x - v.pos.x) * v.facing - v.w * 0.5;
                gap > -4.0 && gap < sight * 0.8 && (you.y - v.pos.y).abs() < 10.0
            };
            let r = hash2(v.dmg.id as i32, 3, 77) % 100;
            // Most react at once. Some are on the phone.
            let react = if !civil { 0.08 } else if r < 32 { 0.75 + (r as f32) * 0.012 } else { 0.06 + (r as f32) * 0.002 };
            let v = &mut self.vehicles.list[a];
            let d = &mut v.dmg;
            d.patience = if waits { d.patience + dt } else { (d.patience - dt * 0.2).max(0.0) };
            let stop = see || waits && d.patience < 3.2;
            d.notice = if stop { d.notice + dt } else { 0.0 };
            d.brake = stop && d.notice > react;
            if d.brake && s > 120.0 && self.wrecks.skid_t <= 0.0 {
                self.wrecks.skid_t = 0.5;
                self.cues.push(Cue::Skid(v.pos));
            }
            if stop && d.notice > react + 0.3 && d.notice - dt <= react + 0.3 && r % 3 == 0 && self.wrecks.horn_t <= 0.0 {
                self.wrecks.horn_t = 1.2;
                self.cues.push(Cue::CarHorn(v.pos));
            }
        }
        self.wrecks.skid_t -= dt;
        for (n, &a) in ids.iter().enumerate() {
            for &b in ids[n + 1..].iter() {
                self.collide(a, b);
            }
        }
        // Sliding and coasting wrecks bowl over whoever's in the way.
        for &a in ids.iter() {
            let v = &self.vehicles.list[a];
            if v.dmg.crashed && matches!(v.state, VState::Drive | VState::Stop) && v.vel.x.abs() > 110.0 {
                self.run_over(a, false);
            }
        }
    }

    fn collide(&mut self, a: usize, b: usize) {
        let (va, vb) = (&self.vehicles.list[a], &self.vehicles.list[b]);
        let (ca, cb) = (va.center(), vb.center());
        let d = cb - ca;
        let hx = (va.w + vb.w) * 0.5 - 3.0;
        let hy = (va.h + vb.h) * 0.5 - 2.0;
        if d.x.abs() > hx || d.y.abs() > hy {
            return;
        }
        let wild = |v: &Vehicle| v.state == VState::Loose && v.vel.length() > 110.0 || v.state == VState::Driven || v.dmg.crashed && v.vel.x.abs() > 30.0 && !v.dmg.parked;
        let still = |v: &Vehicle| matches!(v.state, VState::Wreck) || v.dmg.crashed || v.state == VState::Stop && !v.dmg.parked;
        let driving = |v: &Vehicle| matches!(v.state, VState::Drive | VState::Stop);
        let same = driving(va) && driving(vb) && va.facing == vb.facing && !va.dmg.parked && !vb.dmg.parked && va.kind.road() && vb.kind.road() && (matches!(va.kind, VKind::Car | VKind::Van) && matches!(vb.kind, VKind::Car | VKind::Van));
        if !(wild(va) || wild(vb) || same || driving(va) && matches!(vb.state, VState::Wreck) || driving(vb) && matches!(va.state, VState::Wreck) || (driving(va) && still(vb) && vb.dmg.crashed) || (driving(vb) && still(va) && va.dmg.crashed)) {
            return;
        }
        // Along whichever way they're furthest apart.
        let side = d.x.abs() / hx > d.y.abs() / hy;
        let n = if side { vec2(if d.x >= 0.0 { 1.0 } else { -1.0 }, 0.0) } else { vec2(0.0, if d.y >= 0.0 { 1.0 } else { -1.0 }) };
        let closing = (va.vel - vb.vel).dot(n);
        let (ma, mb) = (va.mass(), vb.mass());
        let over = if side { hx - d.x.abs() } else { hy - d.y.abs() };
        let by = va.by_player || vb.by_player;
        if closing < 25.0 {
            // Resting against each other: ease apart.
            if side && over > 2.0 && va.dmg.cd <= 0.0 && vb.dmg.cd <= 0.0 && (still(va) || still(vb)) {
                let push = (over * 0.06).min(0.6);
                let (sa, sb) = (mb / (ma + mb), ma / (ma + mb));
                self.vehicles.list[a].pos.x -= n.x * push * sa;
                self.vehicles.list[b].pos.x += n.x * push * sb;
            }
            return;
        }
        let j = closing * 1.12 / (ma + mb);
        let mut at = Vec::with_capacity(4);
        if side {
            let x = if n.x > 0.0 { ca.x + va.w * 0.5 } else { ca.x - va.w * 0.5 };
            let x = x * 0.5 + (if n.x > 0.0 { cb.x - vb.w * 0.5 } else { cb.x + vb.w * 0.5 }) * 0.5;
            let (y0, y1) = ((ca.y - va.h * 0.5).max(cb.y - vb.h * 0.5), (ca.y + va.h * 0.5).min(cb.y + vb.h * 0.5));
            for k in 0..4 {
                at.push(vec2(x, y0 + (y1 - y0) * k as f32 / 3.0));
            }
        } else {
            let (x0, x1) = ((ca.x - va.w * 0.5).max(cb.x - vb.w * 0.5), (ca.x + va.w * 0.5).min(cb.x + vb.w * 0.5));
            let y = if n.y > 0.0 { (ca.y + va.h * 0.5 + cb.y - vb.h * 0.5) * 0.5 } else { (cb.y + vb.h * 0.5 + ca.y - va.h * 0.5) * 0.5 };
            for k in 0..4 {
                at.push(vec2(x0 + (x1 - x0) * k as f32 / 3.0, y));
            }
        }
        let mid = (at[0] + at[3]) * 0.5;
        for (i, dv, share) in [(a, -n * j * mb, mb / (ma + mb)), (b, n * j * ma, ma / (ma + mb))] {
            let v = &mut self.vehicles.list[i];
            v.vel += dv;
            v.dmg.jolt += dv;
            if side {
                v.pos.x += dv.x.signum() * (over * 0.5).min(4.0) * share * if v.dmg.parked { 0.3 } else { 1.0 };
            }
            if by {
                v.by_player = true;
            }
            if closing > 55.0 {
                v.crumple(&at, dv.normalize_or(n), force(closing) * (0.45 + share));
                // A crash breaks a car; it's the fire that finishes it.
                let left = v.hp - closing * 0.1 * (0.3 + share);
                v.hp = left.max(v.hp.min(v.dmg.max_hp * 0.12));
                let light = v.mass() < 2.4;
                if light && matches!(v.state, VState::Drive | VState::Stop) {
                    v.dmg.crashed = true;
                    v.dmg.parked = false;
                    v.siren = false;
                    if v.kind == VKind::Police || v.kind == VKind::Armed {
                        v.goal = v.pos.x;
                    }
                }
                if light && dv.length() > 300.0 && v.state != VState::Driven {
                    // Off its wheels.
                    v.state = VState::Loose;
                    v.vel.y -= dv.length() * 0.3;
                    v.av += dv.x.signum() * dv.length() / 300.0;
                }
                if v.state == VState::Wreck {
                    v.state = VState::Loose;
                }
            }
            v.dmg.cd = 0.2;
        }
        if closing > 55.0 {
            self.wrecks.crashes += 1;
            let k = (closing / 420.0).min(1.0);
            self.cues.push(Cue::Crunch(mid, k));
            self.sparks_off(mid, 4 + (closing / 40.0) as usize, vec2(0.0, -closing * 0.3));
            let far = ((self.cam - mid).length() / 700.0).min(1.0);
            self.shake((0.1 + 0.4 * k) * (1.0 - far));
            self.people.alarm(&self.world, mid, 200.0, 0.7);
            if by && self.wrecks.crashes >= 3 && self.stats.time > 1.0 {
                self.news_once("pileup", "TAILBACKS THROUGH TOWN: MOTORISTS 'ADVISED TO WALK'");
            }
        }
    }

    // ----------------------------------------------------------------- crews

    /// Smoke, fire, what comes off, and the people inside.
    fn step_crews(&mut self, dt: f32) {
        let cam = self.cam.x;
        let panic = self.heat.stars > 0 || self.violence_t > 0.0;
        for vi in 0..self.vehicles.list.len() {
            let v = &mut self.vehicles.list[vi];
            if v.gone || v.kind.flies() {
                continue;
            }
            v.dmg.cd = (v.dmg.cd - dt).max(0.0);
            v.dmg.turn = (v.dmg.turn - dt * 5.0).max(0.0);
            if matches!(v.state, VState::Drive | VState::Stop | VState::Driven) {
                v.dmg.spin += v.vel.x * v.facing * dt / v.kind.wheel_r();
            }
            if v.unloaded {
                v.dmg.crew = 0;
            }
            let jolt = std::mem::take(&mut v.dmg.jolt);
            let shed = std::mem::take(&mut v.dmg.shed);
            if (v.pos.x - cam).abs() > 1400.0 {
                v.dmg.off |= shed;
                continue;
            }
            if shed != 0 {
                self.shed(vi, shed, jolt);
            }
            // Smoke, then flames, then the bang.
            let v = &mut self.vehicles.list[vi];
            let k = v.hp / v.dmg.max_hp;
            if v.kind.road() && !v.exploded && k < 0.5 {
                let burning = v.dmg.burning(v.hp);
                let nose = v.to_world(v.bent(vec2(v.w * 0.36, v.h * 0.6)));
                if self.rng.chance(if burning { 0.7 } else { 0.25 }) {
                    let col = if burning && self.rng.chance(0.5) { 0xff8a30 } else if k < 0.3 { 0x2c2a2a } else { 0x9a9a9c };
                    self.world.parts_push(Particle { x: nose.x + self.rng.sym() * 5.0, y: nose.y, vx: self.rng.sym() * 14.0, vy: -36.0 - self.rng.f() * 40.0, col, kind: PK::Smoke, mat: AIR, life: 0.7 + self.rng.f() * 0.8, size: 2 + burning as u8 });
                }
                if burning {
                    v.hp -= v.dmg.max_hp * 0.03 * dt;
                    if v.dmg.fuse > 0.0 {
                        v.dmg.fuse -= dt;
                        if v.dmg.fuse <= 0.0 {
                            v.hp = -1.0;
                        }
                    }
                    if self.rng.chance(dt * 1.6) {
                        self.cues.push(Cue::Fire(nose));
                    }
                }
            }
            let v = &mut self.vehicles.list[vi];
            if v.dmg.crew == 0 || v.exploded {
                continue;
            }
            // Through the glass.
            let hit = jolt.length();
            if hit > EJECT_V {
                let go = v.vel - jolt;
                let n = if hit > EJECT_V * 1.35 { v.dmg.crew.min(if v.kind == VKind::Coach { 4 } else { 2 }) } else { 1 };
                for k in 0..n {
                    self.eject(vi, k, go, hit);
                }
                continue;
            }
            // Climbing out: after a crash, off your hands, or giving up on the queue.
            let v = &mut self.vehicles.list[vi];
            let slow = v.vel.length() < 14.0;
            let held = v.state == VState::Held;
            let done = v.state == VState::Wreck || v.dmg.crashed && slow || held || panic && v.dmg.brake && slow && matches!(v.kind, VKind::Car | VKind::Van);
            v.dmg.out_t = if done { v.dmg.out_t + dt } else { 0.0 };
            if !done {
                continue;
            }
            let burning = v.dmg.burning(v.hp);
            let trapped = v.cabin() > 4.2 || v.state == VState::Wreck && v.ang.cos() < 0.0;
            let c = v.center();
            if trapped {
                // They aren't getting out of that.
                if v.dmg.out_t > 0.5 && (v.dmg.out_t * if burning { 1.4 } else { 0.4 }).fract() < dt * if burning { 1.4 } else { 0.4 } {
                    let f = v.dmg.id % 2 == 0;
                    self.cues.push(Cue::Scream(c, f));
                    if burning {
                        self.bonus_text(c - vec2(0.0, 24.0), "THE DOOR WON'T OPEN!", 0xff9060);
                    }
                }
                continue;
            }
            let wait = 0.8 + (v.dmg.id % 7) as f32 * 0.14;
            if v.dmg.out_t < wait {
                continue;
            }
            v.dmg.out_t = wait - 0.45;
            v.dmg.crew -= 1;
            let (kind, id, seat, foot, facing) = (v.kind, v.dmg.id, v.dmg.crew, v.pos, v.facing);
            let i = self.rider(kind, id, seat, vec2(c.x - facing * 6.0, foot.y));
            let p = &mut self.people.list[i];
            p.hurt_k = 0.25;
            p.fear = if burning || held || panic { 2.4 } else { 0.5 };
            p.danger = c;
            if held {
                p.ragdoll = true;
                throw(p, vec2(-facing * 90.0, -60.0));
                let (h, f) = (p.head(), p.female);
                self.cues.push(Cue::Scream(h, f));
            } else if p.role == Role::Civ {
                if seat == 0 && self.wrecks.horn_t <= 0.4 {
                    self.wrecks.horn_t = 1.6;
                    self.bonus_text(vec2(c.x, foot.y - 40.0), SHOUTS[(hash2(id as i32, 1, 1) % 12) as usize], 0xe8e4d8);
                }
            }
        }
    }

    /// Parts that broke off become bodies of their own; glass goes everywhere.
    fn shed(&mut self, vi: usize, parts: u16, jolt: Vec2) {
        let parts = parts & !self.vehicles.list[vi].dmg.off;
        self.vehicles.list[vi].dmg.off |= parts;
        let v = self.vehicles.list[vi].clone();
        let c = v.center();
        for (part, x, y, _) in v.kind.fixings().iter().filter(|f| f.0 & parts != 0) {
            let at = v.to_world(v.bent(vec2(x * v.w * 0.5, y * v.h)));
            let out = (at - c).normalize_or(vec2(0.0, -1.0));
            if part & GLASSES != 0 {
                for _ in 0..14 {
                    let q = v.vel * 0.7 - jolt * 0.3 + out * 60.0 + vec2(self.rng.sym() * 110.0, -self.rng.f() * 120.0);
                    self.world.parts_push(Particle { x: at.x + self.rng.sym() * 5.0, y: at.y + self.rng.sym() * 3.0, vx: q.x, vy: q.y, col: 0xb8d4dc, kind: PK::Glass, mat: AIR, life: 2.5, size: 1 });
                }
                self.cues.push(Cue::Glass(at));
                continue;
            }
            let wheel = part & (WHEEL_F | WHEEL_R) != 0;
            let boom = if v.exploded { 1.0 } else { 0.0 };
            let vel = v.vel * 0.85 - jolt * 0.25 + out * (70.0 + 200.0 * boom) + vec2(self.rng.sym() * (60.0 + 160.0 * boom), -110.0 - self.rng.f() * (130.0 + 300.0 * boom));
            let r = match *part {
                WHEEL_F | WHEEL_R => v.kind.wheel_r(),
                BONNET => 8.5,
                DOOR => 6.0,
                _ => 5.0,
            };
            let col = if v.exploded { 0x2a2624 } else { v.color };
            let av = if wheel { vel.x / r } else { self.rng.sym() * 14.0 };
            if self.wrecks.parts.len() >= MAX_PARTS {
                let k = self.wrecks.parts.iter().position(|p| p.asleep()).unwrap_or(0);
                self.wrecks.parts.remove(k);
            }
            self.wrecks.parts.push(Part { kind: *part, pos: at - vec2(0.0, 2.0), vel, ang: v.ang, av, r, col, still: 0.0, by: v.by_player, hot: 2.5 * boom, hit: 0 });
        }
    }

    fn step_loose_parts(&mut self, dt: f32) {
        let mut ps = std::mem::take(&mut self.wrecks.parts);
        let mut cues = std::mem::take(&mut self.cues);
        self.people.method = How::Crush;
        let cam = self.cam.x;
        for p in ps.iter_mut() {
            if (p.pos.x - cam).abs() > 1500.0 {
                continue;
            }
            let bang = p.step(&self.world, dt);
            if bang > 120.0 {
                cues.push(Cue::Clang(p.pos, (bang / 500.0).min(1.0)));
            }
            let s = p.vel.length();
            if s < 190.0 {
                continue;
            }
            for i in 0..self.people.list.len() {
                let q = &self.people.list[i];
                if q.gone || q.held || q.id == p.hit || self.wrecks.recent.iter().any(|r| r.0 == q.id) || (q.x - p.pos.x).abs() > 80.0 && !q.ragdoll {
                    continue;
                }
                let near = q.body.p[q.body.nearest(p.pos)];
                if (near - p.pos).length() < p.r + 3.0 {
                    p.hit = q.id;
                    let k = if p.wheel() { 0.13 } else { 0.11 };
                    self.people.hurt(i, near, p.vel * 0.7, s * k, &mut self.world, &mut cues, p.by);
                    p.vel *= 0.6;
                    break;
                }
            }
        }
        ps.retain(|p| p.pos.y < self.world.h as f32 + 20.0);
        self.wrecks.parts = ps;
        self.cues = cues;
    }

    // --------------------------------------------------------------- driving

    /// Whoever's in front of it: up over the bonnet, or under.
    fn run_over(&mut self, vi: usize, you: bool) {
        let v = &self.vehicles.list[vi];
        let (vel, s, pos, w, h, by) = (v.vel, v.vel.x.abs(), v.pos, v.w, v.h, v.by_player);
        if s < 60.0 {
            return;
        }
        let way = vel.x.signum();
        let mut hits = 0;
        for i in 0..self.people.list.len() {
            let p = &self.people.list[i];
            if p.gone || p.held || self.wrecks.recent.iter().any(|r| r.0 == p.id) {
                continue;
            }
            let c = p.body.center();
            if (c.x - pos.x).abs() > w * 0.5 + 4.0 || c.y < pos.y - h - 14.0 || c.y > pos.y + 4.0 || p.indoors && !you {
                continue;
            }
            // Already going the same way (on the bonnet): leave them to it.
            if p.ragdoll && (p.body.vel(CHEST).x - vel.x) * way > -50.0 {
                continue;
            }
            let (id, down) = (p.id, p.ragdoll);
            let alive = p.alive;
            self.wrecks.recent.push((id, 0.55));
            let mut cues = std::mem::take(&mut self.cues);
            self.people.method = How::Ram;
            if down {
                // Under the wheels.
                self.people.hurt(i, c, vec2(vel.x * 0.25, 30.0), 16.0 + s * 0.05, &mut self.world, &mut cues, by);
                self.world.splat(c, 8.0, 160);
            } else {
                self.people.hurt(i, c, vec2(vel.x * 0.95, -90.0 - s * 0.55), s * 0.17, &mut self.world, &mut cues, by);
            }
            self.cues = cues;
            if !alive && down {
                continue;
            }
            hits += 1;
            self.world.spray_blood(c, vec2(way, -0.5), 8 + (s / 30.0) as usize, 160.0 + s * 0.3);
            let v = &mut self.vehicles.list[vi];
            v.dmg.blood = (v.dmg.blood + 0.18).min(1.0);
            v.vel.x *= if down { 0.985 } else { 0.95 };
            if !down {
                let nose = v.to_world(vec2(v.w * 0.5 * way * v.facing, v.h * 0.45));
                v.crumple(&[nose], vec2(-way, 0.3), (s / 130.0).min(4.0));
                if s > 330.0 {
                    v.dmg.shed |= SCREEN & !v.dmg.off;
                }
                v.hp -= s * 0.012;
            }
            if you {
                self.cues.push(Cue::PunchHeavy(c));
                self.shake(0.1 + s * 0.0004);
                self.stop(if s > 260.0 { 0.035 } else { 0.0 });
                self.kick(vec2(way, 0.0), 5.0);
            }
        }
        if hits > 0 && by && !self.player.disguised {
            self.incident(pos, 1.0);
        } else if hits > 0 && you {
            self.hit_and_run(pos, 9.0 * hits as f32);
        }
    }

    /// The top of the ground under `x`, near `y`: climbs a little, sees a drop. None: a wall.
    fn road_under(&self, x: f32, y: f32) -> Option<f32> {
        let (x, y) = (x as i32, y as i32);
        let climb = 11;
        if self.world.walk_blocked(x, y - climb) {
            return None;
        }
        (y - climb + 1..y + 60).find(|yy| self.world.walk_blocked(x, *yy)).map(|v| v as f32).or(Some(y as f32 + 60.0))
    }

    fn step_driving(&mut self, inp: &Input, dt: f32) {
        self.wrecks.skid = (self.wrecks.skid - DT * 4.0).max(0.0);
        self.wrecks.load = (self.wrecks.load - DT * 3.0).max(0.0);
        if self.wrecks.drive.is_none() {
            return;
        }
        let Some(vi) = self.driving() else {
            self.wrecks.drive = None;
            return;
        };
        let taken = self.extract.map(|e| e.grabbed).unwrap_or(false);
        if !self.player.alive() || taken || self.player.state != PState::Free {
            self.leave_car();
            return;
        }
        if !self.player.disguised {
            self.burst_out(vi);
            return;
        }
        if self.vehicles.list[vi].exploded {
            // It died under you.
            let v = &self.vehicles.list[vi];
            let vel = v.vel;
            self.leave_car();
            self.vehicles.list[vi].state = VState::Loose;
            self.player.iframes = 0.0;
            self.player.hurt(24.0, vec2(vel.x * 0.4, -430.0));
            self.reveal();
            return;
        }
        if inp.jump_p || inp.up && inp.axis().x == 0.0 {
            self.leave_car();
            return;
        }
        // What they fire at you hits the car.
        let mut shots = Vec::new();
        {
            let v = &self.vehicles.list[vi];
            for p in self.proj.iter_mut() {
                if matches!(p.kind, ProjK::Shot { .. } | ProjK::Pole { .. } | ProjK::Flash | ProjK::Pulse) {
                    continue;
                }
                let step = p.vel * DT;
                if (0..=6).any(|k| v.contains(p.pos + step * (k as f32 / 6.0), 1.0)) {
                    shots.push((p.pos + step * 0.5, p.vel, p.kind));
                    p.life = -1.0;
                }
            }
        }
        if !shots.is_empty() {
            self.proj.retain(|p| p.life > 0.0);
        }
        for (at, vel, kind) in shots {
            match kind {
                ProjK::Bullet { dmg } | ProjK::Shot { dmg } => {
                    let v = &mut self.vehicles.list[vi];
                    v.hp -= dmg * 0.55;
                    v.dmg.shed |= if self.rng.chance(0.2) { [SCREEN, SIDES, REAR][self.rng.int(0, 3) as usize] & !v.dmg.off } else { 0 };
                    self.cues.push(Cue::Clang(at, 0.4));
                    self.sparks_off(at, 3, -vel * 0.05);
                }
                ProjK::Rocket | ProjK::Bomb => self.explode(at, 24.0, 260.0, false),
                _ => {}
            }
        }
        // The controls.
        let ram = inp.dash_h;
        let ice = if self.condition(super::conditions::Kind::Snow) { 0.4 } else { 1.0 };
        let ax = inp.axis().x;
        let v = &mut self.vehicles.list[vi];
        let (top, acc) = v.kind.pace();
        let wheels = v.wheels();
        let grip = [0.25, 0.65, 1.0][wheels as usize] * ice;
        let sick = if v.hp < v.dmg.max_hp * 0.25 { 0.7 } else { 1.0 };
        let top = top * if ram { 1.15 } else { 1.0 } * sick * [0.0, 0.5, 1.0][wheels as usize];
        let hw = v.w * 0.5;
        let mut dust = 0.0f32;
        let mut want_pitch = 0.0;
        if !v.dmg.air {
            let s = v.vel.x;
            if inp.down {
                // Everything locked.
                let b = 980.0 * grip * dt;
                v.vel.x -= s.clamp(-b, b);
                if s.abs() > 60.0 {
                    dust = 1.0;
                    want_pitch = s.signum() * 0.07;
                }
            } else if ax != 0.0 && s * ax < -30.0 {
                // The other way: round it comes, tyres screaming.
                v.vel.x += ax * 1150.0 * grip * dt;
                dust = 1.0;
                want_pitch = ax * 0.05;
                self.wrecks.load = 1.0;
            } else if ax != 0.0 {
                let k = (1.0 - s.abs() / top.max(1.0)).clamp(-0.6, 1.0);
                v.vel.x += ax * acc * if k > 0.0 { 0.35 + 0.95 * k } else { k } * grip * dt;
                self.wrecks.load = 1.0;
                if s.abs() < 170.0 {
                    dust = 0.8;
                }
                want_pitch = -ax * 0.05 * k.max(0.0);
            } else {
                let b = 110.0 * dt;
                v.vel.x -= s.clamp(-b, b);
            }
            if ax != 0.0 && ax != v.facing && s * ax > -300.0 {
                v.facing = ax;
                v.dmg.turn = 1.0;
            }
            if wheels < 2.0 {
                let b = (2.0 - wheels) * 150.0 * dt;
                v.vel.x -= v.vel.x.clamp(-b, b);
            }
        } else {
            // In the air you can only lean.
            v.av += ax * 5.0 * dt;
            v.vel.y += 1100.0 * self.world.grav_k * dt;
        }
        v.dmg.pitch += (want_pitch - v.dmg.pitch) * (dt * 9.0).min(1.0);
        let (facing, sgn, speed) = (v.facing, if v.vel.x == 0.0 { v.facing } else { v.vel.x.signum() }, v.vel.x.abs());
        let (vpos, h) = (v.pos, v.h);
        // Smoke off the tyres, sparks off a bare hub.
        if dust > 0.0 {
            self.wrecks.skid = self.wrecks.skid.max(if speed > 90.0 { dust } else { 0.3 });
            let x = vpos.x - facing * hw * HUB;
            for _ in 0..2 {
                self.world.parts_push(Particle { x: x + self.rng.sym() * 4.0, y: vpos.y - 1.0, vx: -ax * 60.0 + self.rng.sym() * 30.0, vy: -10.0 - self.rng.f() * 26.0, col: 0xc8c4bc, kind: PK::Smoke, mat: AIR, life: 0.5 + self.rng.f() * 0.4, size: 2 });
            }
            if speed > 150.0 && ax * sgn <= 0.0 && self.wrecks.skid_t <= 0.0 {
                self.wrecks.skid_t = 0.45;
                self.cues.push(Cue::Skid(vpos));
            }
        }
        if wheels < 2.0 && speed > 60.0 && !self.vehicles.list[vi].dmg.air {
            let off = self.vehicles.list[vi].dmg.off;
            let x = if off & WHEEL_F != 0 { HUB } else { -HUB };
            self.sparks_off(vec2(vpos.x + facing * hw * x, vpos.y - 1.0), 2, vec2(-sgn * speed * 0.6, 0.0));
            if self.tick % 14 == 0 {
                self.cues.push(Cue::Grind(vpos));
            }
        }
        if inp.punch_p && self.player.gun.is_none() && self.wrecks.horn_t <= 0.0 {
            self.wrecks.horn_t = 0.4;
            self.cues.push(Cue::CarHorn(vpos));
            self.people.alarm(&self.world, vpos + vec2(sgn * 60.0, -12.0), 170.0, 0.9);
        }
        self.car_through(vi, ram && speed > 120.0);
        // Move, and sit on the ground.
        let (x, vel) = {
            let v = &self.vehicles.list[vi];
            ((v.pos.x + v.vel.x * dt).clamp(self.road.0.max(0.0) + hw + 4.0, self.road.1 - hw - 4.0), v.vel)
        };
        let base = hw * HUB;
        let y = vpos.y;
        let (l, r) = (self.road_under(x - base, y), self.road_under(x + base, y));
        let (l, r) = (l.unwrap_or(y), r.unwrap_or(y));
        let g = (l + r) * 0.5;
        let slope = (r - l).atan2(base * 2.0);
        let mut land = 0.0;
        let v = &mut self.vehicles.list[vi];
        if x <= self.road.0 + hw + 4.0 || x >= self.road.1 - hw - 4.0 {
            v.vel.x = 0.0;
        }
        v.pos.x = x;
        if v.dmg.air {
            v.pos.y += vel.y * dt;
            v.ang += v.av * dt;
            if v.pos.y >= g.min(l.min(r) + 6.0) {
                land = vel.y;
                v.pos.y = g;
                v.dmg.air = false;
                v.vel.y = 0.0;
                v.av = 0.0;
            }
        } else {
            let drop = g - y;
            // Off the top of something at speed: it keeps the way it was going.
            if drop > 3.0 + vel.x.abs() * dt * 0.7 || vel.y < -90.0 && drop > vel.y * dt + 2.0 {
                v.dmg.air = true;
                v.av = v.ang * 0.4;
                v.pos.y += vel.y * dt;
            } else {
                v.pos.y += drop * 0.55;
                v.vel.y = (drop / dt.max(0.001)).clamp(-330.0, 260.0) * 0.5 + vel.y * 0.4;
                v.ang += (slope - v.ang) * 0.4;
            }
        }
        if land != 0.0 {
            let v = &mut self.vehicles.list[vi];
            let tilt = (v.ang - slope).rem_euclid(std::f32::consts::TAU);
            let tilt = if tilt > std::f32::consts::PI { tilt - std::f32::consts::TAU } else { tilt };
            if tilt.abs() > 1.35 {
                // Roof first.
                v.state = VState::Loose;
                v.vel.y = -60.0;
                v.hp -= v.dmg.max_hp * 0.3;
                v.flatten(v.pos.x, 7.0);
                self.cues.push(Cue::Crunch(vpos, 0.8));
                self.shake(0.4);
                self.leave_car();
                self.vehicles.list[vi].state = VState::Loose;
                self.bonus_text(vpos - vec2(0.0, 40.0), "WRITTEN OFF", 0xff8050);
                return;
            }
            v.ang = slope;
            if land > 200.0 {
                v.hp -= (land - 200.0) * 0.05;
                let f = (land - 200.0) / 120.0;
                let under = [v.to_world(vec2(-base, 0.0)), v.to_world(vec2(base, 0.0))];
                v.crumple(&under, vec2(0.0, -1.0), f.min(4.0));
                v.dmg.pitch = 0.08 * v.facing;
                self.cues.push(Cue::Land(vpos, 1.0));
                self.cues.push(Cue::Clang(vpos, 0.7));
                self.shake((land / 1400.0).min(0.4));
                for k in 0..10 {
                    let s = if k % 2 == 0 { 1.0 } else { -1.0 };
                    self.world.parts_push(Particle { x: x + s * base, y: g - 1.0, vx: s * (20.0 + self.rng.f() * 70.0), vy: -self.rng.f() * 40.0, col: 0xa8a298, kind: PK::Dust, mat: AIR, life: 0.6, size: 2 });
                }
            }
        }
        self.run_over(vi, true);
        // People in front get out of the way if they've the wits to.
        if speed > 180.0 && self.tick % 10 == 0 {
            self.people.alarm(&self.world, vec2(vpos.x + sgn * (hw + 70.0), vpos.y - 14.0), 90.0, 0.7);
        }
        // You ride in it.
        let v = &self.vehicles.list[vi];
        let (at, vel) = (v.pos, v.vel);
        let p = &mut self.player;
        p.m.pos = at - vec2(0.0, h * 0.1);
        p.m.vel = vel;
        p.m.on_ground = true;
        p.facing = facing;
        p.iframes = p.iframes.max(0.1);
        p.since_hurt += dt;
        p.aim_pt = inp.aim;
        p.aim = (inp.aim - p.chest()).normalize_or(vec2(facing, 0.0));
        p.biomass = (p.biomass - 0.12 * p.hunger_k * p.mods.hunger * dt).max(1.0);
        if p.since_hurt > 3.5 && !p.starving() {
            p.hp = (p.hp + dt * 10.0 * p.mods.regen).min(p.max_hp);
        }
    }

    /// What the nose meets: rubble and walls always, and with your foot down everything on the
    /// pavement too, doors, lamp posts, the lot.
    fn car_through(&mut self, vi: usize, ram: bool) {
        let v = &self.vehicles.list[vi];
        let s = v.vel.x.abs();
        if s < 1.0 {
            return;
        }
        let way = v.vel.x.signum();
        let (h, hw) = (v.h, v.w * 0.5);
        // The nose is up when the car's climbing.
        let pos = v.pos + vec2(0.0, v.ang.clamp(-0.8, 0.8).tan() * way * hw);
        let ahead = (s * DT).ceil() as i32 + 2;
        let x0 = (pos.x + way * (hw - 3.0)) as i32;
        let (mut wall, mut stuff, mut post) = (0, 0, false);
        let mut at_x = x0;
        for k in 0..ahead {
            let x = x0 + way as i32 * k;
            for y in (pos.y - h) as i32..pos.y as i32 {
                let m = self.world.get(x, y);
                if m == AIR {
                    continue;
                }
                let solid = self.world.walk_blocked(x, y);
                if solid && y < pos.y as i32 - 12 {
                    wall += 1;
                } else if ram && kind(m) == Kind::Prop {
                    stuff += 1;
                    post |= matches!(m, POST | TRUNK | BOOTH);
                }
            }
            if wall + stuff > 0 {
                at_x = x;
                break;
            }
        }
        if wall + stuff == 0 {
            return;
        }
        let v = &mut self.vehicles.list[vi];
        let mass = v.mass();
        let nose = vec2(at_x as f32, pos.y - h * 0.5 - 2.0);
        if wall > 0 && s < 150.0 {
            v.vel.x = 0.0;
            return;
        }
        let r = h * 0.5 + if ram { 3.0 } else { 0.0 };
        let n = self.world.blast(nose.x + way * 3.0, nose.y, r, 90.0 + s * 0.55 * mass.min(2.0), vec2(way * s * 0.7, -40.0));
        self.broken_recent += n as f32;
        let v = &mut self.vehicles.list[vi];
        let hard = wall > 3 || post;
        let cost = if hard { 0.0016 } else { 0.0006 } * n as f32 / mass.max(0.8);
        v.vel.x *= (1.0 - cost).clamp(0.72, 0.995);
        let still_wall = wall > 0 && (0..4).any(|k| self.world.walk_blocked(at_x, (pos.y - 13.0) as i32 - k * 2));
        if v.dmg.cd <= 0.0 {
            v.dmg.cd = 0.09;
            let f = if hard { force(s) * 0.4 } else { 1.0 };
            let face = [0.15, 0.4, 0.65].map(|y| v.to_world(vec2(way * v.facing * hw, y * h)));
            v.crumple(&face, vec2(-way, 0.1), f);
            v.hp -= if hard { 3.0 + s * 0.012 } else { 1.0 } / mass.max(0.8);
            self.cues.push(Cue::Smash(nose, if hard { 0.9 } else { 0.5 }));
            if hard {
                self.cues.push(Cue::Crunch(nose, 0.4));
            }
            self.shake(if hard { 0.22 } else { 0.08 });
            self.kick(vec2(way, 0.0), if hard { 6.0 } else { 2.0 });
            self.people.alarm(&self.world, nose, 200.0, 0.8);
            if hard {
                self.hit_and_run(nose, 4.0);
            }
        }
        if still_wall {
            // It held.
            let v = &mut self.vehicles.list[vi];
            v.vel.x *= -0.15;
            v.hp -= s * 0.05;
            v.wrap(at_x as f32, pos.y - h, pos.y, vec2(-way, 0.0), s * 0.7);
            self.cues.push(Cue::Crunch(nose, 1.0));
            self.shake(0.45);
            self.stop(0.05);
        }
    }
}

/// Set a limp body moving.
fn throw(p: &mut super::people::Person, v: Vec2) {
    p.down_t = 0.0;
    for k in 0..p.body.p.len() {
        p.body.o[k] = p.body.p[k] - v * DT;
    }
    p.body.asleep = false;
}

/// Hair, skin and shirt of whoever sits in seat `k` of vehicle `id`, so the head in the window
/// is the one that comes out of it.
pub fn looks(id: u32, k: u8) -> (u32, u32, u32) {
    let r = hash2(id as i32, k as i32, 21) as usize;
    (
        [0x2a1c14, 0x4a3020, 0x8a6a40, 0xc8a868, 0x8a8a8a][r % 5],
        [0xf1c8a8, 0xe0ac88, 0xc68a64, 0x9a6444, 0x6e4630][r / 5 % 5],
        [0x3a5a8a, 0x8a3a3a, 0x3a7a4a, 0xd0d0c8, 0xa07a3a, 0x6a4a8a][r / 25 % 6],
    )
}
