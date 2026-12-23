//! Verlet bodies: 12 points, 11 bones. Posed (kinematic) while someone's on their feet, limp when hit.

use super::world::World;
use macroquad::math::{vec2, Vec2};

pub const HEAD: usize = 0;
pub const NECK: usize = 1;
pub const CHEST: usize = 2;
pub const PELVIS: usize = 3;
pub const LKNEE: usize = 4;
pub const LFOOT: usize = 5;
pub const RKNEE: usize = 6;
pub const RFOOT: usize = 7;
pub const LELB: usize = 8;
pub const LHAND: usize = 9;
pub const RELB: usize = 10;
pub const RHAND: usize = 11;
pub const NP: usize = 12;

/// (parent, child). L is the far side, R the near.
pub const BONES: [(usize, usize); 11] = [
    (NECK, HEAD),
    (NECK, CHEST),
    (CHEST, PELVIS),
    (PELVIS, LKNEE),
    (LKNEE, LFOOT),
    (PELVIS, RKNEE),
    (RKNEE, RFOOT),
    (NECK, LELB),
    (LELB, LHAND),
    (NECK, RELB),
    (RELB, RHAND),
];

/// Bone thickness (half-width in cells at scale 1).
pub const THICK: [f32; 11] = [1.6, 2.6, 2.8, 2.1, 1.6, 2.1, 1.6, 1.3, 1.1, 1.3, 1.1];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pose {
    Stand,
    Walk,
    Run,
    Phone,
    Film,
    Cower,
    Kneel,
    Aim,
    Panic,
    /// On the knees, hands up.
    Surrender,
    /// On the knees, one hand up, the other going behind the back.
    Reach,
    /// Fists up.
    Fists,
    /// The near arm thrown along `aim`, the other guarding.
    Swing,
}

#[derive(Clone, Copy, Debug)]
pub struct Impact {
    pub at: Vec2,
    pub speed: f32,
    pub dir: Vec2,
    pub point: usize,
}

#[derive(Clone)]
pub struct Body {
    pub p: Vec<Vec2>,
    pub o: Vec<Vec2>,
    pub ends: [(usize, usize); 11],
    pub len: [f32; 11],
    pub cut: [bool; 11],
    /// Bones no longer on this body at all: the limb was left lying where it fell.
    pub lost: [bool; 11],
    pub scale: f32,
    pub still_t: f32,
    pub asleep: bool,
}

pub struct PoseArgs {
    pub root: Vec2,
    pub facing: f32,
    pub phase: f32,
    pub pose: Pose,
    pub aim: Vec2,
    pub breathe: f32,
}

impl Body {
    pub fn new(root: Vec2, scale: f32) -> Body {
        let mut b = Body {
            p: vec![root; NP],
            o: vec![root; NP],
            ends: BONES,
            len: [0.0; 11],
            cut: [false; 11],
            lost: [false; 11],
            scale,
            still_t: 0.0,
            asleep: false,
        };
        b.pose(&PoseArgs { root, facing: 1.0, phase: 0.0, pose: Pose::Stand, aim: vec2(1.0, 0.0), breathe: 0.0 }, Vec2::ZERO, true);
        for (i, (a, c)) in BONES.iter().enumerate() {
            b.len[i] = (b.p[*a] - b.p[*c]).length();
        }
        b
    }

    pub fn height(&self) -> f32 {
        32.0 * self.scale
    }

    /// Lay the points out for a pose. `snap` also zeroes velocity; otherwise `vel` is kept.
    pub fn pose(&mut self, a: &PoseArgs, vel: Vec2, snap: bool) {
        let h = self.height();
        let f = a.facing;
        let leg = 0.25 * h;
        let (thigh_l, shin_l) = (leg, leg);
        let up_arm = 0.16 * h;
        let fore = 0.15 * h;
        let ph = a.phase;
        // Leg swing per pose.
        let (swing, bend, lean, crouch) = match a.pose {
            Pose::Stand | Pose::Phone | Pose::Film | Pose::Aim => (0.0, 0.05, 0.0, 0.0),
            Pose::Walk => (0.45, 0.35, 0.05, 0.0),
            Pose::Run | Pose::Panic => (0.85, 0.9, 0.22, 0.03),
            Pose::Cower => (0.0, 1.2, 0.5, 0.28),
            Pose::Fists => (0.4, 0.4, 0.14, 0.03),
            Pose::Swing => (0.4, 0.3, 0.3, 0.04),
            Pose::Kneel | Pose::Surrender | Pose::Reach => (0.0, 1.6, 0.1, 0.25),
        };
        let pelvis_y = a.root.y - (thigh_l + shin_l) * (1.0 - crouch) + (ph * 2.0).sin().abs() * swing * 1.2 - a.breathe * 0.3;
        let pelvis = vec2(a.root.x, pelvis_y);
        let leg_at = |s: f32| -> (Vec2, Vec2) {
            // s in -1..1 swing; returns knee, foot
            let kneel = matches!(a.pose, Pose::Kneel | Pose::Surrender | Pose::Reach);
            let th = s * swing + if kneel { -0.2 } else { 0.0 };
            let knee = pelvis + vec2(th.sin() * f, th.cos()) * thigh_l;
            let kb = (bend * (0.4 + 0.6 * (-s).max(0.0))).max(0.0);
            let sh = th - kb;
            let sh = if kneel { -1.5 } else { sh };
            let foot = knee + vec2(sh.sin() * f, sh.cos()) * shin_l;
            (knee, foot)
        };
        let (lk, lf) = leg_at(ph.sin());
        let (rk, rf) = leg_at((ph + std::f32::consts::PI).sin());
        let torso = 0.22 * h;
        let neck_l = 0.1 * h;
        let lean_v = vec2(lean * f, -1.0).normalize();
        let chest = pelvis + lean_v * torso;
        let neck = chest + lean_v * neck_l;
        let head = neck + vec2(lean * f * 0.5, -1.0).normalize() * (0.09 * h) + vec2(0.0, -a.breathe * 0.2);
        // Arms.
        let arm = |side: f32| -> (Vec2, Vec2) {
            match a.pose {
                Pose::Phone if side > 0.0 => {
                    let e = neck + vec2(f * 2.0, up_arm * 0.9);
                    (e, head + vec2(f * 1.5, 1.0))
                }
                Pose::Film => {
                    let e = neck + vec2(f * up_arm * 0.6, up_arm * 0.6);
                    (e, neck + vec2(f * (up_arm + fore) * 0.7, -1.0))
                }
                Pose::Swing if side > 0.0 => {
                    let d = a.aim.normalize_or(vec2(f, 0.0));
                    let e = neck + d * up_arm;
                    (e, e + d * fore * 1.1)
                }
                Pose::Fists | Pose::Swing => {
                    let bob = (ph + side).sin() * 0.6;
                    let e = neck + vec2(f * up_arm * 0.55, up_arm * 0.75);
                    (e, neck + vec2(f * (up_arm * 0.95 + side * 1.2), 0.5 + bob))
                }
                Pose::Aim => {
                    let d = a.aim.normalize_or(vec2(f, 0.0));
                    let e = neck + d * up_arm + vec2(0.0, 1.0);
                    (e, e + d * fore)
                }
                Pose::Cower => {
                    let e = neck + vec2(f * 3.0, -1.0);
                    (e, head + vec2(f * -1.0, -2.0))
                }
                Pose::Panic => {
                    let s = (ph * 2.0 + side).sin();
                    let e = neck + vec2(f * 1.0 + s * 2.0, -up_arm * 0.7);
                    (e, e + vec2(s * 3.0, -fore * 0.9))
                }
                Pose::Kneel => {
                    let e = neck + vec2(f * up_arm * 0.7, up_arm * 0.5);
                    (e, neck + vec2(f * up_arm * 0.9, -2.0))
                }
                Pose::Reach if side > 0.0 => {
                    // Down, and round to the small of the back.
                    let e = neck + vec2(-f * up_arm * 0.55, up_arm * 0.75);
                    (e, e + vec2(-f * 0.5, fore * 0.8))
                }
                Pose::Surrender | Pose::Reach => {
                    // Hands up, shaking.
                    let shake = (ph * 9.0 + side).sin() * 0.4;
                    let e = neck + vec2(f * side * 2.5, -up_arm * 0.55);
                    (e, e + vec2(f * side * 0.8 + shake, -fore * 0.95))
                }
                _ => {
                    let sw = match a.pose {
                        Pose::Walk => 0.4,
                        Pose::Run => 0.9,
                        _ => 0.03,
                    };
                    let ang = (ph + if side > 0.0 { std::f32::consts::PI } else { 0.0 }).sin() * sw;
                    let e = neck + vec2(ang.sin() * f, ang.cos()) * up_arm;
                    let fa = ang + if a.pose == Pose::Run { 1.2 } else { 0.25 };
                    (e, e + vec2(fa.sin() * f, fa.cos()) * fore)
                }
            }
        };
        let (le, lh) = arm(-1.0);
        let (re, rh) = arm(1.0);
        let tgt = [head, neck, chest, pelvis, lk, lf, rk, rf, le, lh, re, rh];
        let dt = crate::DT;
        for i in 0..NP {
            self.p[i] = tgt[i];
            self.o[i] = if snap { tgt[i] } else { tgt[i] - vel * dt };
        }
        // Severed copies follow their bone's child.
        for b in 0..11 {
            if self.cut[b] {
                let (k, c) = self.ends[b];
                if k >= NP {
                    self.p[k] = self.p[c];
                    self.o[k] = self.o[c];
                }
            }
        }
        self.asleep = false;
        self.still_t = 0.0;
    }

    pub fn push(&mut self, at: Vec2, imp: Vec2, radius: f32) {
        let dt = crate::DT;
        for i in 0..self.p.len() {
            let d = (self.p[i] - at).length();
            let k = (1.0 - d / radius).clamp(0.25, 1.0);
            self.o[i] -= imp * k * dt;
        }
        self.asleep = false;
        self.still_t = 0.0;
    }

    pub fn vel(&self, i: usize) -> Vec2 {
        (self.p[i] - self.o[i]) / crate::DT
    }

    pub fn center(&self) -> Vec2 {
        self.p[CHEST] * 0.5 + self.p[PELVIS] * 0.5
    }

    pub fn nearest(&self, at: Vec2) -> usize {
        let mut best = 0;
        let mut bd = f32::MAX;
        for i in 0..NP {
            let d = (self.p[i] - at).length_squared();
            if d < bd {
                bd = d;
                best = i;
            }
        }
        best
    }

    /// Bone nearest a point.
    pub fn nearest_bone(&self, at: Vec2) -> usize {
        let mut best = 2;
        let mut bd = f32::MAX;
        for (b, (a, c)) in self.ends.iter().enumerate() {
            let (pa, pc) = (self.p[*a], self.p[*c]);
            let d = seg_dist(at, pa, pc);
            if d < bd {
                bd = d;
                best = b;
            }
        }
        best
    }

    /// Is this point still joined to the chest? A severed limb goes on being simulated with the
    /// body, but nothing that happens to it happens to them.
    pub fn attached(&self, point: usize) -> bool {
        if !self.cut.iter().any(|c| *c) {
            return true;
        }
        let mut on = 1u32 << CHEST;
        loop {
            let was = on;
            for (a, c) in self.ends.iter() {
                if on >> a & 1 != on >> c & 1 {
                    on |= 1 << a | 1 << c;
                }
            }
            if on == was {
                return on >> point & 1 == 1;
            }
        }
    }

    /// Cut a bone: its child side gets its own copy of the parent joint.
    pub fn sever(&mut self, b: usize) -> bool {
        if b == 1 || self.cut[b] {
            return false;
        }
        let (a, c) = self.ends[b];
        let k = self.p.len();
        self.p.push(self.p[a]);
        self.o.push(self.o[a]);
        self.ends[b] = (k, c);
        self.cut[b] = true;
        true
    }

    /// Verlet step with world collision. Returns hard impacts.
    pub fn step(&mut self, w: &World, gravity: f32, dt: f32, pinned: Option<(usize, Vec2)>, out: &mut Vec<Impact>) {
        // `p - o` is always a full tick's worth of movement, whatever `dt` is, so that slow motion
        // slows a body in flight as well as its fall.
        let r = dt / crate::DT;
        if self.asleep || r < 0.001 {
            return;
        }
        let slow = r < 0.999;
        let n = self.p.len();
        let mut was = [0.0f32; 32];
        let mut maxv = 0.0f32;
        for i in 0..n {
            let v = (self.p[i] - self.o[i]) * 0.995;
            was[i.min(31)] = v.length();
            let v = if slow { v * r } else { v };
            let old = self.p[i];
            self.o[i] = old;
            let mut np = old + v + vec2(0.0, gravity * dt * dt);
            // Swept collision.
            let d = np - old;
            let len = d.length();
            let steps = len.ceil().max(1.0) as i32;
            let st = d / steps as f32;
            let mut cur = old;
            let mut hit = false;
            for _ in 0..steps {
                let nx = cur + st;
                if w.body_blocked(nx.x.floor() as i32, nx.y.floor() as i32) {
                    hit = true;
                    // Which axis?
                    let bx = w.body_blocked(nx.x.floor() as i32, cur.y.floor() as i32);
                    let by = w.body_blocked(cur.x.floor() as i32, nx.y.floor() as i32);
                    let speed = len / dt;
                    let vel = v / dt;
                    let dir;
                    if by && !bx {
                        // Floor or ceiling: slide with friction.
                        np = vec2(cur.x + st.x * (steps as f32) * 0.0, cur.y);
                        np.x = cur.x + (nx.x - cur.x);
                        self.o[i] = vec2(np.x - v.x * 0.72, np.y + v.y * 0.18);
                        dir = vec2(0.0, vel.y.signum());
                    } else if bx && !by {
                        np = vec2(cur.x, nx.y);
                        self.o[i] = vec2(np.x + v.x * 0.22, np.y - v.y * 0.85);
                        dir = vec2(vel.x.signum(), 0.0);
                    } else {
                        np = cur;
                        self.o[i] = cur + v * 0.2;
                        dir = vel.normalize_or(vec2(0.0, 1.0));
                    }
                    if speed > 240.0 {
                        out.push(Impact { at: nx, speed, dir, point: i });
                    }
                    break;
                }
                cur = nx;
            }
            if !hit {
                np = cur;
            }
            // Started inside something (debris landed on it): float up.
            if w.body_blocked(np.x.floor() as i32, np.y.floor() as i32) {
                for up in 1..8 {
                    // Pressed up into a ceiling: back down, not out through the floor above.
                    if w.slab(np.x.floor() as i32, np.y.floor() as i32) && !w.body_blocked(np.x.floor() as i32, (np.y + up as f32).floor() as i32) {
                        np.y += up as f32;
                        self.o[i].y = np.y;
                        break;
                    }
                    if !w.body_blocked(np.x.floor() as i32, (np.y - up as f32).floor() as i32) {
                        np.y -= up as f32;
                        self.o[i].y = np.y;
                        break;
                    }
                }
            }
            self.p[i] = np;
            maxv = maxv.max((self.p[i] - self.o[i]).length());
        }
        if let Some((pi, at)) = pinned {
            self.p[pi] = at;
        }
        for _ in 0..5 {
            for b in 0..11 {
                let (a, c) = self.ends[b];
                let d = self.p[c] - self.p[a];
                let l = d.length().max(0.001);
                let diff = (l - self.len[b]) / l * 0.5;
                let off = d * diff;
                self.p[a] += off;
                self.p[c] -= off;
            }
            // Keep the head off the chest (a soft spine).
            if !self.cut[0] && !self.cut[1] {
                let d = self.p[HEAD] - self.p[CHEST];
                let l = d.length().max(0.001);
                let want = self.len[0] + self.len[1] * 0.85;
                if l < want {
                    let off = d * ((l - want) / l * 0.25);
                    self.p[HEAD] -= off;
                    self.p[CHEST] += off;
                }
            }
            if let Some((pi, at)) = pinned {
                self.p[pi] = at;
            }
        }
        if slow {
            for i in 0..n {
                let v = ((self.p[i] - self.o[i]) / r).clamp_length_max(was[i.min(31)] * 1.25 + 2.0);
                self.o[i] = self.p[i] - v;
            }
            maxv /= r;
        }
        if maxv < 0.08 {
            self.still_t += dt;
            if self.still_t > 1.2 && pinned.is_none() {
                self.asleep = true;
            }
        } else {
            self.still_t = 0.0;
        }
    }

    /// All points' average speed.
    pub fn speed(&self) -> f32 {
        let mut s = 0.0;
        for i in 0..NP {
            s += self.vel(i).length();
        }
        s / NP as f32
    }
}

pub fn seg_dist(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(0.0001)).clamp(0.0, 1.0);
    (a + ab * t - p).length()
}
