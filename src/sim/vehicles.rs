//! Cars, vans and the helicopter. Traffic drives in the road plane (in front of the buildings);
//! once you punch, throw or wreck one it's in the world plane and hits what it meets.

use super::mat::*;
use super::world::World;
use crate::rng::Rng;
use macroquad::math::{vec2, Vec2};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VKind {
    Car,
    Van,
    Police,
    Armed,
    Truck,
    Decon,
    Heli,
    /// A fighter: strafing runs and bombs at five stars.
    Jet,
    /// The army's: rolls up to range and shells you. Heavy, but you can lift it.
    Tank,
    /// Peyle Coaches, full.
    Coach,
}

impl VKind {
    pub fn flies(self) -> bool {
        matches!(self, VKind::Heli | VKind::Jet)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum VState {
    Drive,
    Stop,
    Loose,
    Held,
    Wreck,
    /// You're at the wheel (`wrecks.rs` moves it).
    Driven,
}

#[derive(Clone)]
pub struct Vehicle {
    pub kind: VKind,
    pub pos: Vec2,
    pub vel: Vec2,
    pub w: f32,
    pub h: f32,
    pub facing: f32,
    pub hp: f32,
    pub color: u32,
    pub state: VState,
    pub ang: f32,
    pub av: f32,
    pub fire: f32,
    pub unloaded: bool,
    pub goal: f32,
    pub cruise: f32,
    pub siren: bool,
    pub t: f32,
    pub cool: f32,
    pub by_player: bool,
    pub gone: bool,
    pub relic: bool,
    pub stopped_t: f32,
    pub exploded: bool,
    /// Dents, lost parts, the people in it (`wrecks.rs`).
    pub dmg: super::wrecks::Damage,
}

#[derive(Clone, Copy, Debug)]
pub enum VEvent {
    Explode { at: Vec2, by_player: bool, kind: VKind, relic: bool },
    Crash { at: Vec2, speed: f32, by_player: bool },
    Unload { at: Vec2, kind: VKind },
    HeliShot { from: Vec2, dir: Vec2 },
    /// A jet's cannon (heavier than the gunner's rifle).
    Cannon { from: Vec2, dir: Vec2 },
    /// A tank's gun.
    Shell { from: Vec2, dir: Vec2 },
    /// A bomb let go from a jet.
    Bomb { from: Vec2, vel: Vec2 },
}

const CAR_COLS: [u32; 8] = [0xb02a2a, 0x2a4a8a, 0xd0d0d0, 0x2a2a2a, 0x3a6a3a, 0xc8a030, 0x6a6a74, 0x8a3a6a];

impl Vehicle {
    pub fn new(kind: VKind, x: f32, y: f32, facing: f32, rng: &mut Rng) -> Vehicle {
        let (w, h, hp, color, cruise) = match kind {
            VKind::Car => (56.0, 20.0, 90.0, *rng.pick(&CAR_COLS), rng.range(130.0, 205.0)),
            VKind::Van => (60.0, 27.0, 130.0, 0xd8d8d0, 140.0),
            VKind::Police => (58.0, 21.0, 120.0, 0xe8e8e8, 240.0),
            VKind::Armed => (62.0, 28.0, 200.0, 0x22262e, 220.0),
            VKind::Truck => (78.0, 32.0, 320.0, 0x4a5236, 180.0),
            VKind::Decon => (64.0, 28.0, 420.0, 0x1a1a1e, 150.0),
            VKind::Heli => (64.0, 20.0, 260.0, 0x1e2630, 160.0),
            VKind::Jet => (58.0, 12.0, 150.0, 0x5a6470, 620.0),
            VKind::Tank => (84.0, 30.0, 520.0, 0x4a5236, 90.0),
            VKind::Coach => (104.0, 36.0, 300.0, 0xe8e0cc, 205.0),
        };
        Vehicle {
            kind,
            pos: vec2(x, y),
            vel: vec2(facing * cruise, 0.0),
            w,
            h,
            facing,
            hp,
            color,
            state: VState::Drive,
            ang: 0.0,
            av: 0.0,
            fire: 0.0,
            unloaded: false,
            goal: f32::NAN,
            cruise,
            siren: matches!(kind, VKind::Police | VKind::Armed),
            t: 0.0,
            cool: 1.0,
            by_player: false,
            gone: false,
            relic: false,
            stopped_t: 0.0,
            exploded: false,
            dmg: Default::default(),
        }
    }

    pub fn center(&self) -> Vec2 {
        self.pos - vec2(0.0, self.h * 0.5)
    }

    pub fn contains(&self, p: Vec2, pad: f32) -> bool {
        let c = self.center();
        let d = p - c;
        let (s, co) = (-self.ang).sin_cos();
        let l = vec2(d.x * co - d.y * s, d.x * s + d.y * co);
        l.x.abs() < self.w * 0.5 + pad && l.y.abs() < self.h * 0.5 + pad
    }

    pub fn hurt(&mut self, dmg: f32, imp: Vec2, by_player: bool) {
        self.dent(dmg, imp);
        if self.exploded {
            self.vel += imp * 0.5;
            if imp.length() > 200.0 {
                self.state = VState::Loose;
            }
            return;
        }
        self.hp -= dmg;
        if by_player {
            self.by_player = true;
        }
        let mass = self.mass();
        self.vel += imp / mass.max(0.6);
        if imp.length() > 250.0 && !matches!(self.state, VState::Held | VState::Driven) {
            self.state = VState::Loose;
            self.av += imp.x.signum() * (imp.length() / 900.0) * 3.0 * if imp.y < -100.0 { 1.0 } else { 0.4 };
            self.siren = false;
        }
    }
}

pub struct Vehicles {
    pub list: Vec<Vehicle>,
    pub rng: Rng,
    pub traffic_t: f32,
    made: u32,
}

impl Vehicles {
    pub fn new(seed: u64) -> Vehicles {
        Vehicles { list: Vec::new(), rng: Rng::new(seed ^ 0xCA75), traffic_t: 0.0, made: 0 }
    }

    /// Drop finished vehicles (only when no index into the list is held).
    pub fn prune(&mut self) {
        self.list.retain(|v| !v.gone);
    }

    pub fn spawn(&mut self, kind: VKind, x: f32, y: f32, facing: f32) -> usize {
        let mut v = Vehicle::new(kind, x, y, facing, &mut self.rng);
        self.made += 1;
        v.dmg = super::wrecks::Damage::new(self.made, kind, v.hp);
        self.list.push(v);
        self.list.len() - 1
    }

    /// Ambient traffic: enter at the edges of what you can see.
    pub fn traffic(&mut self, cam_x: f32, road: (f32, f32), ground: f32, calm: bool, dt: f32) {
        self.traffic_t -= dt;
        let n = self.list.iter().filter(|v| matches!(v.kind, VKind::Car | VKind::Van) && v.state == VState::Drive && (v.pos.x - cam_x).abs() < 900.0).count();
        if self.traffic_t <= 0.0 && n < if calm { 4 } else { 1 } {
            self.traffic_t = self.rng.range(1.5, 4.0);
            let facing = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
            let x = cam_x - facing * 560.0;
            if x > road.0 + 40.0 && x < road.1 - 40.0 {
                let kind = if self.rng.chance(0.2) { VKind::Van } else { VKind::Car };
                self.spawn(kind, x, ground, facing);
            }
        }
    }

    pub fn step(&mut self, w: &mut World, cam_x: f32, ground: f32, player: Vec2, panic: bool, dt: f32, out: &mut Vec<VEvent>) {
        let n = self.list.len();
        for i in 0..n {
            if self.list[i].gone {
                continue;
            }
            let rng = &mut self.rng;
            let v = &mut self.list[i];
            v.t += dt;
            v.cool -= dt;
            if v.fire > 0.0 {
                v.fire -= dt;
                if rng.chance(0.4) {
                    let at = v.center() + vec2(rng.sym() * v.w * 0.4, -v.h * 0.4);
                    w.parts_push(super::world::Particle { x: at.x, y: at.y, vx: rng.sym() * 20.0, vy: -40.0 - rng.f() * 60.0, col: if rng.chance(0.5) { 0xff9030 } else { 0x403c3c }, kind: super::world::PK::Smoke, mat: 0, life: 1.2 + rng.f(), size: 2 });
                }
            }
            match v.state {
                VState::Held | VState::Driven => {}
                VState::Drive | VState::Stop if v.kind == VKind::Jet => {
                    // A strafing run: low over you, guns, a bomb, then out and round again.
                    let alt = (ground - 250.0).min(player.y - 150.0).max(50.0);
                    let ahead = (player.x - v.pos.x) * v.facing;
                    v.vel.x += (v.facing * v.cruise - v.vel.x) * (dt * 2.0).min(1.0);
                    v.vel.y = (alt - v.pos.y) * 1.5;
                    v.pos += v.vel * dt;
                    v.ang = (v.vel.y / 1200.0).clamp(-0.2, 0.2) * v.facing;
                    if ahead > 30.0 && ahead < 380.0 && v.cool <= 0.0 && (v.t % 6.0) > 1.0 {
                        let from = v.center() + vec2(v.facing * 26.0, 4.0);
                        let dir = (player - from).normalize_or_zero().rotate(Vec2::from_angle(rng.sym() * 0.06));
                        if w.line_of_sight(from, player) {
                            out.push(VEvent::Cannon { from, dir });
                        }
                        v.cool = 0.07;
                    }
                    if ahead.abs() < 30.0 && v.goal.is_nan() {
                        // Bombs away, once a pass.
                        v.goal = 1.0;
                        out.push(VEvent::Bomb { from: v.center() + vec2(0.0, 8.0), vel: v.vel * 0.6 });
                    }
                    if ahead < -900.0 {
                        v.facing = -v.facing;
                        v.goal = f32::NAN;
                        v.vel.x *= -0.4;
                    }
                    if v.pos.x < -300.0 || v.pos.x > w.w as f32 + 300.0 {
                        v.facing = -v.facing;
                        v.goal = f32::NAN;
                    }
                }
                VState::Drive | VState::Stop if v.kind != VKind::Heli => {
                    // Road plane: no grid collision, just the ground line.
                    if v.kind == VKind::Tank {
                        // Up to range, then stand and shell.
                        let d = player.x - v.pos.x;
                        v.facing = d.signum();
                        v.goal = player.x - v.facing * 300.0;
                        if d.abs() < 330.0 {
                            v.goal = v.pos.x;
                        }
                        let from = v.center() + vec2(v.facing * 50.0, -13.0);
                        if v.cool <= 0.0 && d.abs() < 520.0 {
                            v.cool = 3.2;
                            let aim = player + vec2(rng.sym() * 24.0, rng.sym() * 12.0);
                            out.push(VEvent::Shell { from, dir: (aim - from).normalize_or(vec2(v.facing, 0.0)) });
                            v.vel.x -= v.facing * 60.0;
                        }
                    }
                    let mut want = v.cruise * v.facing;
                    if !v.goal.is_nan() {
                        let d = v.goal - v.pos.x;
                        if d.abs() < 30.0 || d.signum() != v.facing {
                            want = 0.0;
                        } else {
                            want = v.cruise * v.facing * (d.abs() / 80.0).min(1.0);
                        }
                    }
                    if v.dmg.crashed || v.dmg.crew == 0 && !v.unloaded && v.kind.road() {
                        want = 0.0;
                    } else if panic && matches!(v.kind, VKind::Car | VKind::Van) {
                        // Floor it away from you.
                        let away = -(player.x - v.pos.x).signum();
                        if (player.x - v.pos.x).abs() < 300.0 && away != v.facing && v.vel.x.abs() < 40.0 {
                            v.facing = away;
                        }
                        want = v.facing * 260.0;
                    }
                    // A hole in the road or a heap of rubble on it: stop short and wait for the plates.
                    let hills = !w.road_h.is_empty();
                    let ground = if hills { w.lane_at(v.pos.x, v.pos.y) } else { ground };
                    let raised = hills && ground < w.land_at(v.pos.x) - 20.0;
                    let mut gy = ground as i32;
                    let look = v.facing * (v.w * 0.5 + 6.0 + v.vel.x.abs() * 0.35);
                    let fx = (v.pos.x + look) as i32;
                    let span = (v.pos.x + v.facing * v.w * 0.5) as i32;
                    let (a, b) = if fx < span { (fx, span) } else { (span, fx) };
                    let mut obstacle = false;
                    let mut x = if v.kind == VKind::Tank { b + 1 } else { a };
                    while x <= b {
                        if hills {
                            gy = w.lane_at(x as f32, v.pos.y) as i32;
                            if gy as f32 > ground + 40.0 {
                                // The road just ends.
                                obstacle = true;
                                break;
                            }
                        }
                        if w.inb(x, gy) && (!w.walk_blocked(x, gy) && !w.walk_blocked(x, gy + 1) || w.walk_blocked(x, gy - 6)) {
                            obstacle = true;
                            break;
                        }
                        x += 2;
                    }
                    // Up on a deck, people who are fleeing you don't look where it stops.
                    if obstacle && !(raised && panic && matches!(v.kind, VKind::Car | VKind::Van | VKind::Coach)) {
                        want = 0.0;
                        if v.vel.x.abs() > 30.0 {
                            v.vel.x *= 1.0 - (dt * 8.0).min(1.0);
                        }
                    }
                    // Brake for what the driver's seen; a wreck slides, one you bailed out of rolls on.
                    if v.dmg.brake {
                        want = 0.0;
                    }
                    let slow = if v.dmg.coast { 50.0 } else if v.dmg.brake { 560.0 } else { 400.0 };
                    v.vel.x += if want == 0.0 { -v.vel.x.clamp(-slow * dt, slow * dt) } else { (want - v.vel.x).clamp(-400.0 * dt, 300.0 * dt) };
                    v.pos.x += v.vel.x * dt;
                    v.pos.y = ground;
                    if hills && v.hug(w, dt) {
                        continue;
                    }
                    if v.vel.x.abs() < 5.0 {
                        v.stopped_t += dt;
                        v.state = VState::Stop;
                    } else {
                        v.stopped_t = 0.0;
                        v.state = VState::Drive;
                    }
                    if matches!(v.kind, VKind::Police | VKind::Armed | VKind::Truck) && v.state == VState::Stop && !v.unloaded && !v.goal.is_nan() {
                        v.unloaded = true;
                        out.push(VEvent::Unload { at: v.pos, kind: v.kind });
                    }
                    if (v.pos.x - cam_x).abs() > 2200.0 && matches!(v.kind, VKind::Car | VKind::Van) {
                        v.gone = true;
                    }
                    if v.pos.x < -100.0 || v.pos.x > w.w as f32 + 100.0 {
                        v.gone = true;
                    }
                }
                VState::Drive | VState::Stop => {
                    // Helicopter: hold a station above and beside you, and let the gunner work.
                    let side = if (player.x - v.pos.x) > 0.0 { -1.0 } else { 1.0 };
                    let goal = vec2(player.x + side * 160.0, (player.y - 170.0).min(ground - 200.0).max(60.0));
                    let d = goal - v.pos;
                    let want = d.normalize_or_zero() * (d.length() * 1.6).min(v.cruise);
                    v.vel += (want - v.vel) * (dt * 1.6).min(1.0);
                    v.pos += v.vel * dt;
                    v.ang = (v.vel.x / 600.0).clamp(-0.25, 0.25);
                    v.facing = (player.x - v.pos.x).signum();
                    if v.cool <= 0.0 && (player - v.center()).length() < 420.0 {
                        let from = v.center() + vec2(v.facing * 14.0, 10.0);
                        let dir = (player - from).normalize_or_zero().rotate(Vec2::from_angle(rng.sym() * 0.07));
                        if w.line_of_sight(from, player) {
                            out.push(VEvent::HeliShot { from, dir });
                        }
                        v.cool = if (v.t % 3.0) < 1.4 { 0.11 } else { 0.6 };
                    }
                }
                VState::Loose | VState::Wreck => {
                    if v.state == VState::Wreck && v.vel.length() < 1.0 && v.kind != VKind::Heli {
                        continue;
                    }
                    v.vel.y += 1100.0 * w.grav_k * dt;
                    let before = v.vel;
                    v.pos += v.vel * dt;
                    v.ang += v.av * dt;
                    // Collide the four corners and the middle of each side.
                    let c = v.center();
                    let (s, co) = v.ang.sin_cos();
                    let mut hit = None;
                    for (lx, ly) in [(-0.5, -0.5), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5), (0.0, 0.5), (0.0, -0.5), (-0.5, 0.0), (0.5, 0.0)] {
                        // The bent body, not the box it left the factory in.
                        let g = v.give(vec2(lx * v.w * v.facing, (0.5 - ly) * v.h));
                        let l = vec2(lx * v.w + g.x * v.facing, ly * v.h - g.y - if ly > 0.0 { v.belly(lx * v.facing) } else { 0.0 });
                        let p = c + vec2(l.x * co - l.y * s, l.x * s + l.y * co);
                        if w.walk_blocked(p.x as i32, p.y as i32) || p.y >= ground && v.kind != VKind::Heli && p.y >= ground + 1.0 && w.walk_blocked(p.x as i32, ground as i32) || v.kind.road() && v.vel.x.abs() > 160.0 && super::wrecks::upright(w, p) {
                            hit = Some(p);
                            break;
                        }
                    }
                    if let Some(p) = hit {
                        v.pos -= v.vel * dt;
                        let speed = before.length();
                        if speed > 90.0 {
                            v.press(w, p, before);
                        }
                        if speed > 260.0 {
                            out.push(VEvent::Crash { at: p, speed, by_player: v.by_player });
                            let r = (speed / 45.0).min(20.0);
                            w.blast(p.x, p.y, r, speed * 0.3, before * 0.5);
                            v.hp -= speed * 0.12;
                            // Crunch, a breath, then the bang.
                            v.cook(0.55);
                        }
                        // Bounce and tumble.
                        let below = w.walk_blocked(c.x as i32, (c.y + v.h) as i32);
                        if below || p.y > c.y {
                            v.vel.y = -v.vel.y * 0.25;
                            v.vel.x *= 0.7;
                            v.av *= 0.6;
                            // Settle flat or on the roof.
                            let k = (v.ang / std::f32::consts::PI).round() * std::f32::consts::PI;
                            v.ang += (k - v.ang) * 0.3;
                        } else {
                            v.vel.x = -v.vel.x * 0.3;
                            v.av = -v.av * 0.5;
                        }
                        v.dmg.jolt += v.vel - before;
                        if v.vel.length() < 25.0 {
                            v.vel = Vec2::ZERO;
                            v.av = 0.0;
                            v.state = VState::Wreck;
                            if v.kind == VKind::Heli {
                                v.hp = 0.0;
                            }
                        }
                    }
                    if v.pos.y > w.h as f32 + 50.0 {
                        v.gone = true;
                    }
                }
            }
            if v.hp <= 0.0 && !v.exploded {
                v.exploded = true;
                out.push(VEvent::Explode { at: v.center(), by_player: v.by_player, kind: v.kind, relic: v.relic });
                v.fire = 9.0;
                v.color = 0x2a2624;
                v.siren = false;
                v.relic = false;
                if v.state != VState::Held {
                    v.state = VState::Loose;
                    v.vel += vec2(rng.sym() * 60.0, -380.0);
                    v.av += rng.sym() * 4.0;
                }
            }
        }
        let _ = WATER;
    }
}
