//! What's particular to open country and the raised motorway (`maps/moor.rs`, `maps/motorway.rs`):
//! turbines, pylons, the bog, the standing stones; spans of deck, their traffic, petrol pumps
//! and signs. The builders fill in a `Land`; `Game::step_land` runs it.

use super::body::CHEST;
use super::game::{Fx, Game};
use super::gen::District;
use super::mat::*;
use super::people::{Act, People};
use super::people::How;
use super::player::Input;
use super::vehicles::{VKind, VState, Vehicle};
use super::world::{Particle, World, F_LIT, PK};
use super::Cue;
use macroquad::math::{vec2, Vec2};

/// Tip bits (`Game::tip`), clear of `game::tip`.
pub const TIP_BOG: u32 = 14;
pub const TIP_ROTOR: u32 = 15;
pub const TIP_SPAN: u32 = 16;
pub const TIP_ALTAR: u32 = 17;

/// A wind turbine's rotor. Up, it turns; its tower gone, it's a wheel.
#[derive(Clone, Debug)]
pub struct Rotor {
    pub hub: Vec2,
    pub ang: f32,
    pub av: f32,
    pub vel: Vec2,
    pub len: f32,
    pub blades: [bool; 3],
    pub hp: [f32; 3],
    pub up: bool,
    pub rest: bool,
    pub cut_t: f32,
}

impl Rotor {
    pub fn new(hub: Vec2, len: f32, ang: f32) -> Rotor {
        Rotor { hub, ang, av: 1.5, vel: Vec2::ZERO, len, blades: [true; 3], hp: [55.0; 3], up: true, rest: false, cut_t: 0.0 }
    }
    pub fn tip(&self, k: usize) -> Vec2 {
        self.hub + Vec2::from_angle(self.ang + k as f32 * std::f32::consts::TAU / 3.0) * self.len
    }
    /// The nearest blade to `p` and how far off it is.
    fn nearest(&self, p: Vec2) -> Option<(usize, f32)> {
        (0..3).filter(|k| self.blades[*k]).map(|k| (k, seg_dist(p, self.hub, self.tip(k)))).min_by(|a, b| a.1.total_cmp(&b.1))
    }
}

/// A blade that's come off.
#[derive(Clone, Debug)]
pub struct Blade {
    pub pos: Vec2,
    pub vel: Vec2,
    pub ang: f32,
    pub av: f32,
    pub len: f32,
    pub rest: bool,
}

impl Blade {
    pub fn ends(&self) -> (Vec2, Vec2) {
        let d = Vec2::from_angle(self.ang) * self.len * 0.5;
        (self.pos - d, self.pos + d)
    }
}

#[derive(Clone, Debug)]
pub struct Pylon {
    pub top: Vec2,
    pub up: bool,
}

/// One length of deck on its pier, cut off from its neighbours by the joints.
#[derive(Clone, Debug)]
pub struct Span {
    pub x0: i32,
    pub x1: i32,
    pub pier: i32,
    pub fell: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Board {
    /// Blue, over the carriageway.
    Motorway,
    /// White, by the road.
    Local,
    /// Yellow: works.
    Works,
}

/// A sign: SHEET cells with its words drawn on by the renderer while enough of it is left.
#[derive(Clone, Debug)]
pub struct Sign {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub board: Board,
    pub lines: Vec<String>,
    /// What the gantry says once you're news.
    pub alt: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Pump {
    pub at: Vec2,
    pub live: bool,
}

/// State for one descent (`Game::land`).
#[derive(Clone, Default)]
pub struct Land {
    pub on: bool,
    /// This map runs its own traffic.
    pub own_traffic: bool,
    pub rotors: Vec<Rotor>,
    pub blades: Vec<Blade>,
    pub pylons: Vec<Pylon>,
    /// Loose wire ends: (where from, where it lies, seconds of life left).
    pub live_wires: Vec<(Vec2, Vec2, f32)>,
    pub power_cut: bool,
    /// (from, to, the water's surface).
    pub bogs: Vec<(f32, f32, f32)>,
    pub altar: Option<Vec2>,
    pub given: Vec<u32>,
    pub spans: Vec<Span>,
    /// Spans on their way down: (from, to, seconds).
    pub falling: Vec<(i32, i32, f32)>,
    pub signs: Vec<Sign>,
    pub pumps: Vec<Pump>,
    /// Where the unfinished ramp stops, and the way it was going.
    pub ramp_end: f32,
    pub ramp_dir: f32,
    pub fuses: Vec<(Vec2, f32)>,
    pub traffic_t: f32,
    pub street_t: f32,
    pub splash_t: f32,
    pub t: f32,
}

fn seg_dist(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let d = b - a;
    let k = ((p - a).dot(d) / d.length_squared().max(1.0)).clamp(0.0, 1.0);
    (a + d * k - p).length()
}

impl Land {
    /// Somewhere to leave a car: not in a bog, on a bank or under a pier.
    pub fn can_park(&self, w: &World, x: f32) -> bool {
        if !self.on {
            return true;
        }
        let gap = w.land_at(x) - w.road_at(x);
        (gap == 0.0 || gap > 60.0) && (w.land_at(x - 30.0) - w.land_at(x + 30.0)).abs() < 14.0 && !self.bogs.iter().any(|b| x > b.0 - 40.0 && x < b.1 + 40.0)
    }
    pub fn in_bog(&self, p: Vec2) -> bool {
        self.bogs.iter().any(|b| p.x > b.0 && p.x < b.1 && p.y > b.2 + 1.0)
    }
}

impl Vehicle {
    /// On hills and decks: tilt to the road, and let go when it isn't there. True once falling.
    pub(crate) fn hug(&mut self, w: &World, dt: f32) -> bool {
        let (x, y) = (self.pos.x, self.pos.y);
        let slope = ((w.lane_at(x + 12.0, y) - w.lane_at(x - 12.0, y)) / 24.0).clamp(-0.6, 0.6);
        let raised = y < w.land_at(x) - 20.0;
        let ended = w.lane_at(x, y) > y + 14.0;
        let gone = raised && [-0.25f32, 0.0, 0.25].iter().all(|k| (0..4).all(|d| !w.walk_blocked((x + k * self.w) as i32, y as i32 + d)));
        if ended || gone {
            self.state = VState::Loose;
            self.siren = false;
            self.by_player = true;
            if ended {
                // Off the end of the ramp, up the way it was pointing.
                self.pos.y -= 3.0;
                self.vel.y = -(self.vel.x.abs() * 0.3).max(40.0);
                self.av = self.facing * 0.5;
            } else {
                self.av = self.facing * 0.3;
            }
            self.hp = self.hp.min(60.0);
            return true;
        }
        self.ang += (slope.atan() - self.ang) * (dt * 10.0).min(1.0);
        false
    }
}

impl People {
    /// Someone on a rope: hand over hand, nothing else. True while they're on it.
    pub(crate) fn step_rope(&mut self, i: usize, dt: f32) -> bool {
        let p = &mut self.list[i];
        let Some(to) = p.rope else { return false };
        if p.ragdoll || !p.alive || p.held {
            p.rope = None;
            return false;
        }
        let d = to - p.y;
        // Down is quicker than up.
        let step = if d > 0.0 { 170.0 } else { 95.0 } * dt;
        if d.abs() <= step {
            p.y = to;
            p.rope = None;
            p.climbing = false;
            return false;
        }
        p.y += d.signum() * step;
        p.vx = 0.0;
        p.phase += dt * 10.0;
        let args = super::body::PoseArgs { root: vec2(p.x, p.y), facing: p.facing, phase: p.phase, pose: super::body::Pose::Run, aim: vec2(p.facing, 0.0), breathe: 0.0 };
        p.body.pose(&args, vec2(0.0, 0.0), false);
        true
    }
}

impl Game {
    /// The level you're on at `x`: the deck if you're up there, or else the ground.
    pub fn level_at(&self, x: f32) -> f32 {
        if self.world.land_h.is_empty() {
            return self.world.road_y as f32;
        }
        self.world.lane_at(x, self.player.m.pos.y - 6.0)
    }

    /// A blow or a blast near something of the map's.
    pub(crate) fn strike_land(&mut self, at: Vec2, r: f32, dmg: f32, imp: Vec2) -> bool {
        if !self.land.on {
            return false;
        }
        let mut hit = false;
        let mut off = Vec::new();
        for ro in self.land.rotors.iter_mut() {
            if (ro.hub - at).length() > ro.len + r + 10.0 {
                continue;
            }
            let Some((k, d)) = ro.nearest(at) else { continue };
            if d > r * 0.6 + 6.0 {
                continue;
            }
            hit = true;
            if !ro.up {
                // Kick it: it's a wheel.
                let push = if imp == Vec2::ZERO { (ro.hub - at).normalize_or_zero() * 500.0 } else { imp };
                ro.vel = (ro.vel + push * 0.45).clamp_length_max(760.0);
                ro.rest = false;
            }
            ro.hp[k] -= dmg;
            if ro.hp[k] <= 0.0 {
                ro.blades[k] = false;
                off.push(shed_blade(ro, k, imp));
            }
        }
        for b in self.land.blades.iter_mut() {
            let (p, q) = b.ends();
            if seg_dist(at, p, q) < r * 0.6 + 5.0 {
                b.vel += imp * 0.6 + vec2(0.0, -60.0);
                b.av += imp.x * 0.008;
                b.rest = false;
                hit = true;
            }
        }
        for b in off {
            self.cues.push(Cue::Smash(b.pos, 0.7));
            self.land.blades.push(b);
        }
        hit
    }

    pub(crate) fn step_land(&mut self, _inp: &Input, dt: f32) {
        if !self.land.on {
            return;
        }
        let mut l = std::mem::take(&mut self.land);
        l.t += dt;
        self.land_rotors(&mut l, dt);
        self.land_blades(&mut l, dt);
        self.land_pylons(&mut l, dt);
        self.land_bog(&mut l, dt);
        self.land_altar(&mut l);
        self.land_spans(&mut l, dt);
        self.land_pumps(&mut l, dt);
        self.land_traffic(&mut l, dt);
        self.land_ropes(&l);
        // Blows struck while it was out don't land on it: only its own.
        l.on = true;
        self.land = l;
    }

    /// Everyone near enough to a moving edge gets hit by it. Returns how many.
    fn mow(&mut self, near: impl Fn(Vec2) -> f32, reach: f32, imp: Vec2, dmg: f32) -> usize {
        self.people.method = How::Crush;
        let mut cues = std::mem::take(&mut self.cues);
        let mut n = 0;
        for i in 0..self.people.list.len() {
            let p = &self.people.list[i];
            if p.gone || p.held || !p.alive {
                continue;
            }
            let c = p.body.p[CHEST];
            if near(c) < reach {
                self.people.hurt(i, c, imp, dmg, &mut self.world, &mut cues, true);
                n += 1;
            }
        }
        self.cues = cues;
        n
    }

    fn land_rotors(&mut self, l: &mut Land, dt: f32) {
        let mut off = Vec::new();
        for ro in l.rotors.iter_mut() {
            ro.cut_t -= dt;
            if (ro.hub.x - self.cam.x).abs() > 1600.0 && (ro.up || ro.rest) {
                continue;
            }
            if ro.up {
                ro.ang += ro.av * dt;
                let (hx, hy) = (ro.hub.x as i32, ro.hub.y as i32);
                let held = (-3..=3).any(|dx| (2..8).any(|dy| self.world.get(hx + dx, hy + dy) == HULL));
                if !held {
                    ro.up = false;
                    ro.vel = vec2(self.rng.sym() * 60.0, 30.0);
                    self.count("rotor", 1.0);
                    self.tip(TIP_ROTOR, "That rotor's a wheel now. Hit it downhill and see who's in the way.");
                    self.news.push("TURBINE FELLED: ACTION GROUP 'DELIGHTED, IN A WAY'".into());
                    self.shake(0.3);
                    continue;
                }
                // Fly through a blade and it comes off.
                let pc = self.player.chest();
                if let Some((k, d)) = ro.nearest(pc) {
                    if d < 9.0 && self.player.m.vel.length() > 320.0 {
                        ro.blades[k] = false;
                        off.push(shed_blade(ro, k, self.player.m.vel * 0.8));
                        self.stop(0.05);
                        self.shake(0.4);
                    }
                }
                // Throw someone into it.
                if ro.cut_t <= 0.0 {
                    for i in 0..self.people.list.len() {
                        let p = &self.people.list[i];
                        if p.gone || p.held || !p.ragdoll {
                            continue;
                        }
                        let c = p.body.p[CHEST];
                        if (c - ro.hub).length() > ro.len + 4.0 {
                            continue;
                        }
                        let Some((k, d)) = ro.nearest(c) else { continue };
                        let v = (c - p.body.o[CHEST]) / crate::DT;
                        if d < 8.0 && v.length() > 60.0 {
                            ro.cut_t = 0.25;
                            let arm = (ro.tip(k) - ro.hub).normalize_or_zero();
                            let spin = arm.perp() * ro.av.signum();
                            let mut cues = std::mem::take(&mut self.cues);
                            self.people.method = How::Crush;
                            let alive = p.alive;
                            self.people.hurt(i, c, spin * 900.0 + vec2(0.0, -80.0), 120.0, &mut self.world, &mut cues, true);
                            self.cues = cues;
                            if alive {
                                self.bonus_text(c - vec2(0.0, 14.0), "WIND POWER", 0xffd060);
                                self.style.meter += 60.0;
                            }
                            break;
                        }
                    }
                }
                continue;
            }
            if ro.rest {
                continue;
            }
            // Off its tower: a wheel with three spokes.
            let slope = (self.world.land_at(ro.hub.x + 20.0) - self.world.land_at(ro.hub.x - 20.0)) / 40.0;
            ro.vel.y += 900.0 * dt;
            ro.vel.x += slope * 620.0 * dt;
            ro.vel.x *= 1.0 - 0.1 * dt;
            ro.hub += ro.vel * dt;
            ro.ang += ro.av * dt;
            let mut pen = 0.0f32;
            let mut wall = None;
            for k in 0..4 {
                let p = if k == 3 { ro.hub + vec2(0.0, 6.0) } else if ro.blades[k] { ro.tip(k) } else { continue };
                let land = self.world.land_at(p.x);
                if let Some(y) = self.world.surface_below(p.x as i32, p.y as i32 - 14, 15) {
                    if (y as f32) < land - 14.0 {
                        wall = Some(p);
                    } else {
                        pen = pen.max(p.y - y as f32);
                    }
                }
                pen = pen.max(p.y - land - 24.0);
            }
            if let Some(p) = wall {
                if ro.vel.length() > 60.0 {
                    let n = self.world.blast(p.x, p.y, 14.0, 330.0, ro.vel * 0.6);
                    ro.vel *= 1.0 - (n as f32 * 0.0004).min(0.2);
                    if n > 30 {
                        self.cues.push(Cue::Smash(p, 0.8));
                        self.shake(0.15);
                    }
                }
            }
            if pen > 0.0 {
                ro.hub.y -= pen;
                if ro.vel.y > 240.0 {
                    self.cues.push(Cue::Slam(ro.hub));
                    self.shake(0.2);
                }
                ro.vel.y = ro.vel.y.min(0.0) - ro.vel.y.max(0.0) * 0.2;
                ro.av += (ro.vel.x / (ro.len * 0.8) - ro.av) * (dt * 14.0).min(1.0);
                if ro.vel.x.abs() < 16.0 && slope.abs() < 0.12 {
                    ro.rest = true;
                }
            }
            if ro.vel.length() > 90.0 {
                let r2 = ro.clone();
                let n = self.mow(|p| r2.nearest(p).map(|b| b.1).unwrap_or(99.0), 8.0, vec2(ro.vel.x * 1.6, -260.0), 95.0);
                if n > 0 {
                    self.bonus_text(ro.hub, "RENEWABLE", 0xffd060);
                }
            }
            ro.hub.x = ro.hub.x.clamp(30.0, self.world.w as f32 - 30.0);
        }
        for b in off {
            self.cues.push(Cue::Smash(b.pos, 0.8));
            l.blades.push(b);
        }
    }

    fn land_blades(&mut self, l: &mut Land, dt: f32) {
        for b in l.blades.iter_mut() {
            if b.rest {
                continue;
            }
            b.vel.y += 900.0 * dt;
            b.pos += b.vel * dt;
            b.ang += b.av * dt;
            let (p, q) = b.ends();
            let mut touched = false;
            for e in [p, q] {
                let y = self.world.surface_below(e.x as i32, e.y as i32 - 20, 21).map(|y| y as f32).unwrap_or(self.world.h as f32 - 5.0);
                if e.y > y {
                    touched = true;
                    if b.vel.y > 260.0 {
                        self.cues.push(Cue::Slam(e));
                        self.world.blast(e.x, e.y, 6.0, 160.0, b.vel * 0.2);
                    }
                    b.pos.y -= e.y - y;
                    let side = (e.x - b.pos.x).signum();
                    b.av = b.av * 0.6 - side * (b.vel.y.max(0.0) * 0.012).min(3.0);
                    b.vel.y = -b.vel.y.max(0.0) * 0.2;
                    b.vel.x *= 0.9;
                }
            }
            if b.vel.length() > 170.0 {
                self.mow(|c| seg_dist(c, p, q), 7.0, b.vel * 0.9, 130.0);
            }
            if touched && b.vel.length() < 45.0 && b.av.abs() < 0.9 {
                // Lie along the ground.
                let (x0, x1) = (b.pos.x - b.len * 0.4, b.pos.x + b.len * 0.4);
                let slope = ((self.world.land_at(x1) - self.world.land_at(x0)) / (x1 - x0)).atan();
                let k = ((b.ang - slope) / std::f32::consts::PI).round() * std::f32::consts::PI + slope;
                b.ang += (k - b.ang) * (dt * 6.0).min(1.0);
                b.av = 0.0;
                b.rest = (k - b.ang).abs() < 0.02;
            }
        }
        if l.blades.len() > 24 {
            l.blades.remove(0);
        }
    }

    fn land_pylons(&mut self, l: &mut Land, dt: f32) {
        if self.tick % 10 == 0 {
            for i in 0..l.pylons.len() {
                let top = l.pylons[i].top;
                if !l.pylons[i].up || (0..30).any(|dy| (-8..=8).any(|dx| self.world.get(top.x as i32 + dx, top.y as i32 + dy) == STEEL)) {
                    continue;
                }
                l.pylons[i].up = false;
                for j in [i.wrapping_sub(1), i + 1] {
                    // The wire hangs from whichever pylon's still up, and its other end is on the ground.
                    if let Some(o) = l.pylons.get(j).filter(|o| o.up).map(|o| o.top) {
                        let x = o.x + (top.x - o.x) * 0.7;
                        l.live_wires.push((o, vec2(x, self.world.land_at(x)), 7.0));
                    }
                }
                self.cues.push(Cue::Laser(top));
                if !l.power_cut {
                    l.power_cut = true;
                    self.banner = Some(("POWER CUT".into(), "Mind the wires. Or don't, and watch who doesn't.".into(), 3.0));
                    self.news.push("3,000 HOMES WITHOUT POWER: 2,990 'HADN'T NOTICED'".into());
                    for f in self.world.flags.iter_mut() {
                        *f &= !F_LIT;
                    }
                    for lp in std::mem::take(&mut self.lamps) {
                        for dy in -6..=6 {
                            for dx in -6..=6 {
                                if self.world.get(lp.x as i32 + dx, lp.y as i32 + dy) == LAMP {
                                    self.world.set(lp.x as i32 + dx, lp.y as i32 + dy, GLASS);
                                }
                            }
                        }
                    }
                }
            }
        }
        for i in 0..l.live_wires.len() {
            let (_, at, t) = l.live_wires[i];
            l.live_wires[i].2 = t - dt;
            if t <= 0.0 {
                continue;
            }
            if self.rng.chance(0.4) {
                let v = vec2(self.rng.sym() * 160.0, -self.rng.f() * 200.0);
                self.world.parts_push(Particle { x: at.x, y: at.y - 2.0, vx: v.x, vy: v.y, col: 0xb0e0ff, kind: PK::Spark, mat: AIR, life: 0.5, size: 1 });
            }
            if self.tick % 24 == 0 {
                if let Some(c) = self.people.list.iter().filter(|p| !p.gone && p.alive).map(|p| p.body.p[CHEST]).find(|c| (*c - at).length() < 64.0) {
                    self.fx.push(Fx::Tracer { a: at, b: c, t: 0.12, col: 0xa0e0ff });
                    self.cues.push(Cue::Laser(at));
                    self.mow(|p| (p - c).length(), 6.0, vec2((c.x - at.x).signum() * 260.0, -260.0), 60.0);
                    self.world.ignite(at.x as i32, at.y as i32 - 3, 3);
                }
            }
        }
        l.live_wires.retain(|w| w.2 > -20.0);
    }

    fn land_bog(&mut self, l: &mut Land, dt: f32) {
        if l.bogs.is_empty() {
            return;
        }
        l.splash_t -= dt;
        let pp = self.player.m.pos;
        if !self.player.flying && l.in_bog(pp) {
            self.player.m.pos.x -= self.player.m.vel.x * dt * 0.55;
            if self.player.m.vel.x.abs() > 30.0 && l.splash_t <= 0.0 {
                l.splash_t = 0.35;
                self.cues.push(Cue::Water(pp));
                for _ in 0..6 {
                    let v = vec2(self.rng.sym() * 60.0, -40.0 - self.rng.f() * 80.0);
                    self.world.parts_push(Particle { x: pp.x, y: pp.y - 8.0, vx: v.x, vy: v.y, col: 0x3a3420, kind: PK::Debris, mat: AIR, life: 1.0, size: 1 });
                }
            }
            self.tip(TIP_BOG, "Bog. It holds whatever wades in, you included. Fly over, and let them come to you.");
        }
        for r in self.rivals.iter_mut() {
            if l.in_bog(r.m.pos) {
                r.m.pos.x -= r.m.vel.x * dt * 0.4;
            }
        }
        for v in self.vehicles.list.iter_mut().filter(|v| v.state == VState::Drive && l.in_bog(v.pos)) {
            v.pos.x -= v.vel.x * dt * 0.5;
        }
        let mut kept = None;
        for p in self.people.list.iter_mut().filter(|p| !p.gone) {
            if !p.ragdoll && p.alive {
                if l.in_bog(vec2(p.x, p.y)) {
                    p.x -= p.vx * dt * 0.6;
                }
            } else if p.counted && !p.held {
                let c = p.body.p[CHEST];
                let still = (c - p.body.o[CHEST]).length() < 0.4;
                if still && l.bogs.iter().any(|b| c.x > b.0 && c.x < b.1 && c.y > b.2 - 6.0) && self.rng.chance(dt / 7.0) {
                    p.gone = true;
                    kept = Some(c);
                }
            }
        }
        if let Some(c) = kept {
            self.cues.push(Cue::Water(c));
            self.bonus_text(c - vec2(0.0, 10.0), "THE BOG KEEPS IT", 0xb0a878);
            for _ in 0..10 {
                let x = c.x + self.rng.sym() * 8.0;
                self.world.parts_push(Particle { x, y: c.y - 4.0, vx: 0.0, vy: -20.0 - self.rng.f() * 40.0, col: 0x5a5434, kind: PK::Dust, mat: AIR, life: 0.8, size: 2 });
            }
        }
    }

    /// The standing stones: somebody dying at the altar is noticed.
    fn land_altar(&mut self, l: &mut Land) {
        let Some(at) = l.altar else { return };
        if self.tick % 6 != 0 {
            return;
        }
        if (self.player.m.pos - at).length() < 110.0 {
            self.tip(TIP_ALTAR, "Old stones. Older than us. Spill something on the flat one: I want to see if they answer.");
        }
        let fresh: Vec<(u32, Vec2)> = self.people.list.iter().filter(|p| !p.alive && !l.given.contains(&p.id)).map(|p| (p.id, p.body.p[CHEST])).filter(|c| (c.1 - at).length() < 46.0).collect();
        for (id, c) in fresh {
            l.given.push(id);
            let sky = vec2(c.x + 30.0, (c.y - 340.0).max(0.0));
            let mid = sky.lerp(c, 0.5) + vec2(self.rng.sym() * 26.0, 0.0);
            self.fx.push(Fx::Tracer { a: sky, b: mid, t: 0.2, col: 0xd0f0ff });
            self.fx.push(Fx::Tracer { a: mid, b: c, t: 0.2, col: 0xd0f0ff });
            self.fx.push(Fx::Flash { at: c, r: 34.0, t: 0.2 });
            self.fx.push(Fx::Ring { at: c, r: 6.0, max: 120.0, t: 0.5, col: 0xb0e8ff });
            self.cues.push(Cue::Explosion(c, 0.5));
            self.shake(0.4);
            self.player.hp = (self.player.hp + 12.0).min(self.player.max_hp);
            self.player.biomass += 6.0;
            self.bonus_text(at - vec2(0.0, 70.0), if l.given.len() % 4 == 0 { "MOTION CARRIED" } else { "THE COUNCIL APPROVES" }, 0xb0e8ff);
        }
    }

    fn land_spans(&mut self, l: &mut Land, dt: f32) {
        if l.spans.is_empty() {
            return;
        }
        // At a sprint you take a pier's legs from under it.
        let (pp, pv) = (self.player.m.pos, self.player.m.vel);
        if pv.x.abs() > 380.0 && !self.player.disguised {
            if let Some(s) = l.spans.iter().find(|s| !s.fell && (s.pier as f32 - pp.x).abs() < 16.0) {
                let y = pp.y as i32 - 14;
                if self.world.get(s.pier, y) == DRYSTONE || self.world.get(s.pier, y) == CONCRETE {
                    let n = self.world.blast(s.pier as f32, y as f32, 17.0, 620.0, pv * 0.5);
                    self.broken_total_add(n);
                    self.player.m.vel.x *= 0.55;
                    self.cues.push(Cue::Smash(pp, 1.0));
                    self.shake(0.4);
                    self.stop(0.05);
                }
            }
        }
        for s in l.spans.iter_mut().filter(|s| !s.fell) {
            if (pp.x - s.pier as f32).abs() < 60.0 && pp.y > self.world.road_at(s.pier as f32) + 60.0 {
                self.tip(TIP_SPAN, "One pier to a span. Break it and the road comes down, and everyone on it.");
            }
            let w = &self.world;
            let gone = (1..6).all(|k| {
                let x = s.x0 + (s.x1 - s.x0) * k / 6;
                // Smoke hanging where it was doesn't hold it up.
                !w.walk_blocked(x, w.road_at(x as f32) as i32 + 6)
            });
            if !gone {
                continue;
            }
            s.fell = true;
            self.count("span", 1.0);
            // What's left of the pier crumbles rather than catching the deck.
            let top = self.world.road_at(s.pier as f32) as i32;
            for y in top..self.world.ground_y {
                for x in s.pier - 60..s.pier + 60 {
                    let m = self.world.get(x, y);
                    if m == CONCRETE || m == DRYSTONE {
                        self.world.set(x, y, AIR);
                        if self.rng.chance(0.12) {
                            let v = vec2(self.rng.sym() * 90.0, -self.rng.f() * 40.0);
                            self.world.parts_push(Particle { x: x as f32, y: y as f32, vx: v.x, vy: v.y, col: 0x8a8882, kind: PK::Debris, mat: RUBBLE, life: 4.0, size: 1 + (x % 5 == 0) as u8 });
                        }
                    }
                }
            }
            l.falling.push((s.x0, s.x1, 0.0));
            let at = vec2(s.pier as f32, top as f32);
            self.cues.push(Cue::Rumble(at, 1.0));
            self.stats.toppled += 1;
            self.stats.souls += 5;
            self.bonus_text(at - vec2(0.0, 30.0), "SPAN DOWN", 0xffc060);
            self.slowmo = self.slowmo.max(0.35);
            self.slow_k = self.slow_k.min(0.4);
            if !self.player.disguised {
                self.heat.add(18.0, self.player.chest());
            }
            if l.falling.len() == 1 {
                self.news.push("ORBITAL COLLAPSE: DIVERSION IN PLACE VIA THE 1970S".into());
            }
        }
        // Landed: it flattens the whole length it falls on, not just where it touched first.
        for k in (0..l.falling.len()).rev() {
            let (x0, x1, t) = l.falling[k];
            l.falling[k].2 = t + dt;
            let mid = (x0 + x1) as f32 * 0.5;
            let coming = self.world.pieces.iter().any(|p| (p.x - mid).abs() < 120.0 && p.mass > 900.0);
            if (coming || t < 0.05) && t < 3.0 {
                continue;
            }
            l.falling.remove(k);
            let g = self.world.land_at(mid);
            let mut x = x0 as f32 + 16.0;
            while x < x1 as f32 - 8.0 {
                let y = self.world.surface_below(x as i32, g as i32 - 110, 130).unwrap_or(g as i32);
                self.world.blast(x, y as f32, 13.0, 300.0, vec2(0.0, 260.0));
                for _ in 0..5 {
                    let v = vec2(self.rng.sym() * 120.0, -self.rng.f() * 70.0);
                    self.world.parts_push(Particle { x, y: g - 4.0, vx: v.x, vy: v.y, col: 0x9a968e, kind: PK::Dust, mat: AIR, life: 1.4 + self.rng.f() * 2.0, size: 3 });
                }
                x += 26.0;
            }
            let (a, b) = (x0 as f32, x1 as f32);
            self.mow(|c| if c.x > a && c.x < b && c.y > g - 70.0 && c.y < g + 20.0 { 0.0 } else { 99.0 }, 1.0, vec2(0.0, 700.0), 170.0);
            for v in self.vehicles.list.iter_mut().filter(|v| v.pos.x > a && v.pos.x < b && v.pos.y > g - 60.0 && !v.kind.flies() && v.state != VState::Held) {
                v.hurt(220.0, vec2(0.0, 200.0), true);
            }
            if self.player.m.pos.x > a && self.player.m.pos.x < b && self.player.m.pos.y > g - 60.0 {
                self.player.hurt(26.0, vec2(0.0, 300.0));
            }
            self.cues.push(Cue::Slam(vec2(mid, g)));
            self.cues.push(Cue::Explosion(vec2(mid, g), 0.8));
            self.shake(0.9);
            self.shot_worth(40.0);
        }
    }

    fn broken_total_add(&mut self, n: u32) {
        self.broken_recent += n as f32;
    }

    fn land_pumps(&mut self, l: &mut Land, dt: f32) {
        for p in l.pumps.iter_mut().filter(|p| p.live) {
            let (x, y) = (p.at.x as i32, p.at.y as i32);
            let left = (0..6).map(|k| (x + k % 3 * 2 - 2, y - 4 - k * 3)).filter(|c| self.world.get(c.0, c.1) == GASPIPE).count();
            if left < 5 {
                p.live = false;
                l.fuses.push((p.at, 0.25));
                self.cues.push(Cue::GasLeak(p.at));
                if l.fuses.len() == 1 && l.t > 1.0 {
                    self.banner = Some(("PAY AT PUMP".into(), "You didn't.".into(), 2.5));
                }
            }
        }
        for f in l.fuses.iter_mut() {
            f.1 -= dt;
        }
        let due: Vec<Vec2> = l.fuses.iter().filter(|f| f.1 <= 0.0).map(|f| f.0).collect();
        l.fuses.retain(|f| f.1 > 0.0);
        for at in due {
            self.explode(at - vec2(0.0, 12.0), 34.0, 460.0, true);
            // Burning petrol, across the forecourt.
            for k in -4..=4 {
                let x = at.x as i32 + k * 14;
                let y = self.world.surface_below(x, at.y as i32 - 20, 60).unwrap_or(at.y as i32);
                self.world.ignite(x, y - 2, 4);
            }
            self.shake(0.5);
            // It gets to the next one along.
            for p in l.pumps.iter_mut().filter(|p| p.live && (p.at - at).length() < 70.0) {
                p.live = false;
                l.fuses.push((p.at, 0.45));
            }
        }
    }

    fn land_traffic(&mut self, l: &mut Land, dt: f32) {
        // Anyone who's come to where the road stops turns round, in the end.
        for v in self.vehicles.list.iter_mut() {
            if matches!(v.kind, VKind::Car | VKind::Van | VKind::Coach) && v.goal.is_nan() && v.cruise > 0.0 && v.stopped_t > 1.4 && !v.dmg.crashed && !v.dmg.brake && v.dmg.crew > 0 {
                v.facing = -v.facing;
                v.stopped_t = 0.0;
            }
        }
        if !l.own_traffic || !self.events || self.cinematic {
            return;
        }
        let panic = self.heat.stars > 0 || self.violence_t > 0.0;
        l.traffic_t -= dt;
        l.street_t -= dt;
        let moor = self.district == District::Moor;
        let (deck, street) = if moor { (0, 2) } else if panic { (4, 1) } else { (9, 2) };
        for up in [true, false] {
            let (cap, t) = if up { (deck, &mut l.traffic_t) } else { (street, &mut l.street_t) };
            if *t > 0.0 || cap == 0 {
                continue;
            }
            *t = if up { self.rng.range(0.35, 1.3) } else if moor { self.rng.range(4.0, 9.0) } else { self.rng.range(3.0, 7.0) };
            let facing = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
            let x = self.cam.x - facing * 590.0;
            if x < 60.0 || x > self.world.w as f32 - 60.0 {
                continue;
            }
            let (road, land) = (self.world.road_at(x), self.world.land_at(x));
            // Up top wants a deck (or the bank it runs on to), still there; below wants daylight.
            if up && (road > self.world.ground_y as f32 - 60.0 || !self.world.walk_blocked(x as i32, road as i32 + 1)) || !up && !moor && land - road < 80.0 {
                continue;
            }
            let y = if up { road } else { land };
            let n = self.vehicles.list.iter().filter(|v| matches!(v.kind, VKind::Car | VKind::Van | VKind::Coach) && v.state == VState::Drive && (v.pos.x - self.cam.x).abs() < 950.0 && (v.pos.y < road + 20.0) == up).count();
            let clear = !self.vehicles.list.iter().any(|v| (v.pos.x - x).abs() < 80.0 && (v.pos.y - y).abs() < 30.0);
            if n >= cap || !clear {
                continue;
            }
            let k = self.rng.f();
            let kind = if up && k < 0.08 { VKind::Coach } else if k < 0.32 { VKind::Van } else { VKind::Car };
            let i = self.vehicles.spawn(kind, x, y, facing);
            if up {
                let v = &mut self.vehicles.list[i];
                v.cruise = v.cruise * 1.35 + self.rng.f() * 30.0;
                v.vel.x = v.cruise * facing;
            }
        }
    }

    /// Forces on the wrong level for you go over the side on a rope, or up one.
    fn land_ropes(&mut self, l: &Land) {
        if l.spans.is_empty() || self.tick % 15 != 0 {
            return;
        }
        let Some(lk) = self.heat.last_known else { return };
        let mut n = self.people.list.iter().filter(|p| p.rope.is_some()).count();
        for i in 0..self.people.list.len() {
            let p = &self.people.list[i];
            if n >= 6 || !p.standing() || !p.role.is_force() || p.indoors || p.disarmed || p.rope.is_some() || p.act == Act::Surrender || (p.x - lk.x).abs() > 170.0 {
                continue;
            }
            let (road, land) = (self.world.road_at(p.x), self.world.land_at(p.x));
            if land - road < 60.0 {
                continue;
            }
            let on_deck = p.y < road + 12.0;
            let want_deck = lk.y < road + 30.0;
            if on_deck == want_deck || !self.world.walk_blocked(p.x as i32, road as i32 + 2) || !self.rng.chance(0.3) {
                continue;
            }
            let to = if want_deck { road } else { self.world.surface_below(p.x as i32, land as i32 - 40, 80).map(|y| y as f32).unwrap_or(land) };
            self.people.list[i].rope = Some(to);
            n += 1;
        }
    }
}

fn shed_blade(ro: &Rotor, k: usize, imp: Vec2) -> Blade {
    let arm = Vec2::from_angle(ro.ang + k as f32 * std::f32::consts::TAU / 3.0);
    Blade { pos: ro.hub + arm * ro.len * 0.5, vel: ro.vel + arm.perp() * ro.av * ro.len * 0.5 + imp * 0.4, ang: arm.y.atan2(arm.x), av: ro.av + imp.x * 0.004, len: ro.len, rest: false }
}
