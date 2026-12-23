//! The sandbox's instruments: serums, rope and welds, a current through the metal, stopped time,
//! and a mop. `toys.rs` calls in here; nothing here exists outside the sandbox except the rope a
//! thrown chain makes.

use super::arsenal::{ArmK, Loose};
use super::body::*;
use super::game::Game;
use super::mat::*;
use super::people::{How, Role, G_BODY};
use super::player::{Held, Input};
use super::support::Rabid;
use super::vehicles::VState;
use super::world::{Particle, PK};
use super::Cue;
use crate::DT;
use macroquad::math::{vec2, Vec2};

/// What's in the needle.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Serum {
    /// Won't stay down.
    Adrenaline,
    /// Goes for whoever's nearest.
    Rage,
    /// Bones snap at a touch.
    Brittle,
    /// No weight at all.
    Helium,
    /// Bursts when hurt.
    Volatile,
    /// Walks on with anything missing.
    Numb,
}

impl Serum {
    pub const ALL: [Serum; 6] = [Serum::Adrenaline, Serum::Rage, Serum::Brittle, Serum::Helium, Serum::Volatile, Serum::Numb];

    pub fn name(self) -> &'static str {
        match self {
            Serum::Adrenaline => "ADRENALINE",
            Serum::Rage => "RAGE",
            Serum::Brittle => "BRITTLE",
            Serum::Helium => "NO WEIGHT",
            Serum::Volatile => "VOLATILE",
            Serum::Numb => "NUMB",
        }
    }
    pub fn color(self) -> u32 {
        match self {
            Serum::Adrenaline => 0xffe050,
            Serum::Rage => 0xff4030,
            Serum::Brittle => 0xf0f0e8,
            Serum::Helium => 0xb090ff,
            Serum::Volatile => 0xff9020,
            Serum::Numb => 0x60a0ff,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Dose {
    pub id: u32,
    pub kind: Serum,
    hp: f32,
    down: bool,
    t: f32,
}

/// One end of a rope.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum End {
    Person(u32, usize),
    /// A vehicle, and where on it (from its middle, unturned).
    Car(usize, Vec2),
    /// The town: this cell, for as long as it's there.
    Fixed(Vec2),
}

#[derive(Clone, Copy, Debug)]
pub struct Link {
    pub a: End,
    pub b: End,
    pub len: f32,
    /// Welded: held at `len`, not just kept within it.
    pub weld: bool,
    /// Chain rather than rope (it only shows).
    pub chain: bool,
    pub t: f32,
}

#[derive(Clone, Default)]
pub struct Lab {
    pub doses: Vec<Dose>,
    pub links: Vec<Link>,
    /// The first end, waiting for a second: (what, weld).
    pub tie: Option<(End, bool)>,
    /// Cells with a current through them, seconds left, and a vehicle that has it.
    pub live: std::collections::HashSet<(i32, i32)>,
    pub live_t: f32,
    pub live_car: Option<usize>,
    /// Time stopped (for everyone else).
    pub frozen: bool,
}

/// Does electricity go through it?
pub fn conducts(m: u8) -> bool {
    matches!(m, STEEL | SHEET | POST | LAMP | HULL | WATER | WATERPIPE | PLATE | BLOOD | GASTANK)
}

impl Game {
    pub(crate) fn step_lab(&mut self, dt: f32) {
        if !self.arsenal.lab.doses.is_empty() {
            self.step_doses(dt);
        }
        if !self.arsenal.lab.links.is_empty() {
            self.step_links(dt);
        }
        if self.arsenal.lab.live_t > 0.0 {
            self.step_current(dt);
        }
    }

    // ------------------------------------------------------------- serums

    /// The person under `at`, if there's one within a finger's width.
    pub fn person_at(&self, at: Vec2) -> Option<usize> {
        self.people.list.iter().enumerate().filter(|(_, p)| !p.gone).map(|(i, p)| (i, (p.body.p[p.body.nearest(at)] - at).length() + if p.alive { 0.0 } else { 4.0 })).filter(|(_, d)| *d < 12.0).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(i, _)| i)
    }

    pub fn inject(&mut self, at: Vec2, s: Serum) -> String {
        let Some(i) = self.person_at(at) else { return "put the cursor on someone".into() };
        let p = &mut self.people.list[i];
        if !p.alive {
            return "too late for them".into();
        }
        p.numb |= matches!(s, Serum::Numb | Serum::Adrenaline);
        let (id, hp, down, neck) = (p.id, p.hp, p.ragdoll, p.body.p[NECK]);
        self.arsenal.lab.doses.retain(|d| !(d.id == id && d.kind == s));
        self.arsenal.lab.doses.push(Dose { id, kind: s, hp, down, t: 0.0 });
        if s == Serum::Rage {
            self.support.rabid.push(Rabid::new(id, 90.0));
        }
        for _ in 0..12 {
            let v = vec2(self.arsenal.dice.0.sym() * 90.0, -self.arsenal.dice.0.f() * 120.0);
            self.world.parts_push(Particle { x: neck.x, y: neck.y, vx: v.x, vy: v.y, col: s.color(), kind: PK::Spark, mat: AIR, life: 0.5, size: 1 });
        }
        self.cues.push(Cue::Serum(neck));
        self.bonus_text(neck - vec2(0.0, 18.0), s.name(), s.color());
        s.name().to_lowercase()
    }

    fn step_doses(&mut self, dt: f32) {
        if dt <= 0.0 {
            return;
        }
        let mut ds = std::mem::take(&mut self.arsenal.lab.doses);
        let you = self.player.chest();
        let mut bangs = Vec::new();
        ds.retain_mut(|d| {
            let Some(i) = self.people.list.iter().position(|p| p.id == d.id && !p.gone) else { return false };
            d.t += dt;
            let p = &mut self.people.list[i];
            let hurt = d.hp - p.hp;
            let fell = p.ragdoll && !d.down;
            let mut keep = p.alive;
            match d.kind {
                Serum::Adrenaline => {
                    // Up again, whatever it was, as long as the head's still on.
                    if !p.headless && !p.body.cut[2] {
                        if !p.alive {
                            p.alive = true;
                            p.counted = false;
                        }
                        keep = true;
                        p.hp = p.hp.max(p.max_hp * 0.5);
                        p.blood = p.blood.max(45.0);
                        p.broken &= !3;
                        if p.ragdoll && !p.held && p.down_t > 0.35 && p.body.speed() < 160.0 {
                            // On their feet before they've finished falling.
                            let c = p.body.p[PELVIS];
                            if self.world.walk_blocked(c.x as i32, self.world.surface_below(c.x as i32, c.y as i32 - 6, 30).unwrap_or(0)) {
                                for k in 0..p.body.p.len() {
                                    p.body.o[k] = p.body.p[k];
                                }
                                p.down_t = 2.0;
                            }
                        }
                        // And never still.
                        if p.standing() && p.vx.abs() > 10.0 {
                            let nx = p.x + p.vx * 0.9 * dt;
                            if !self.world.walk_blocked((nx + p.facing * 4.0) as i32, p.y as i32 - 8) {
                                p.x = nx;
                                p.phase += dt * 9.0;
                            }
                        }
                    }
                }
                Serum::Rage => {}
                Serum::Brittle => {
                    let touched = (p.body.p[p.body.nearest(you)] - you).length() < 13.0 && p.broken != 15;
                    if hurt > 0.5 || fell || touched {
                        for (bit, bone) in [(1u8, 4usize), (2, 6), (4, 8), (8, 10)] {
                            if p.broken & bit == 0 {
                                p.broken |= bit;
                                self.cues.push(Cue::Bone(p.body.p[BONES[bone].1]));
                            }
                        }
                        if !p.ragdoll {
                            p.ragdoll = true;
                            p.down_t = 0.0;
                        }
                        if hurt > 7.0 {
                            // And off it comes.
                            let bone = p.body.nearest_bone(you);
                            let bone = if bone < 3 { [3usize, 5, 7, 9][(p.id % 4) as usize] } else { bone };
                            if p.body.sever(bone) {
                                let q = p.body.p[BONES[bone].0];
                                p.bleed = p.bleed.max(6.0);
                                self.world.spray_blood(q, vec2(0.0, -1.0), 24, 220.0);
                                self.cues.push(Cue::Sever(q));
                            }
                        }
                    }
                }
                Serum::Helium => {
                    // Up they go, and they keep going.
                    keep = true;
                    if !p.held {
                        p.ragdoll = true;
                        p.down_t = 0.0;
                        p.body.asleep = false;
                        let g = G_BODY * self.world.grav_at(p.body.p[CHEST].y) * DT * DT * (dt / DT);
                        for k in 0..p.body.p.len() {
                            let v = p.body.p[k] - p.body.o[k];
                            let v = vec2(v.x * 0.985, (v.y - g * 1.16).max(-1.6 - 0.5 * (k == CHEST) as u8 as f32));
                            p.body.o[k] = p.body.p[k] - v;
                        }
                        if p.body.p[CHEST].y < 26.0 {
                            // Thin air.
                            bangs.push((p.body.p[CHEST], d.id, false));
                            keep = false;
                        }
                    }
                }
                Serum::Volatile => {
                    if hurt > 1.0 || !p.alive || p.burning > 0.0 {
                        bangs.push((p.body.center(), d.id, true));
                        keep = false;
                    }
                }
                Serum::Numb => {
                    // The trunk's all it needs.
                    if !p.body.cut[2] {
                        if !p.alive {
                            p.alive = true;
                        }
                        keep = true;
                        p.hp = p.hp.max(p.max_hp * 0.6);
                        p.blood = p.blood.max(70.0);
                        p.fear = 0.0;
                        if p.act == super::people::Act::Flee {
                            p.act = super::people::Act::Idle;
                        }
                    }
                }
            }
            d.hp = p.hp;
            d.down = p.ragdoll;
            keep
        });
        self.arsenal.lab.doses = ds;
        for (at, id, blast) in bangs {
            if let Some(i) = self.people.list.iter().position(|p| p.id == id) {
                self.harm(i, at, vec2(0.0, -300.0), 200.0, How::Blast);
            }
            if blast {
                self.explode(at, 15.0, 190.0, true);
            }
        }
    }

    // ------------------------------------------------------------- rope and welds

    /// What a rope would fasten to at `at`.
    pub fn end_at(&self, at: Vec2) -> Option<End> {
        if let Some(i) = self.person_at(at) {
            let p = &self.people.list[i];
            return Some(End::Person(p.id, p.body.nearest(at)));
        }
        if let Some(i) = self.vehicles.list.iter().position(|v| !v.gone && v.contains(at, 3.0)) {
            return Some(End::Car(i, at - self.vehicles.list[i].center()));
        }
        let (x, y) = (at.x as i32, at.y as i32);
        (0..9).flat_map(|r| (-r..=r).flat_map(move |a| [(a, -r), (a, r), (-r, a), (r, a)])).map(|(a, b)| (x + a, y + b)).find(|(x, y)| matches!(kind(self.world.get(*x, *y)), Kind::Solid | Kind::Prop)).map(|(x, y)| End::Fixed(vec2(x as f32 + 0.5, y as f32 + 0.5)))
    }

    pub fn end_pos(&self, e: End) -> Option<Vec2> {
        match e {
            End::Person(id, k) => self.people.list.iter().find(|p| p.id == id && !p.gone).map(|p| p.body.p[k.min(p.body.p.len() - 1)]),
            End::Car(i, o) => self.vehicles.list.get(i).filter(|v| !v.gone).map(|v| v.center() + o.rotate(Vec2::from_angle(v.ang))),
            End::Fixed(at) => (-2..=2).any(|a| (-2..=2).any(|b| matches!(kind(self.world.get(at.x as i32 + a, at.y as i32 + b)), Kind::Solid | Kind::Prop))).then_some(at),
        }
    }

    /// Rope or weld: the first use takes hold of something, the second fastens it to the other.
    pub fn tie(&mut self, at: Vec2, weld: bool) -> String {
        let Some(e) = self.end_at(at) else { return "nothing there to fasten".into() };
        self.cues.push(Cue::Net(at));
        match self.arsenal.lab.tie.take().filter(|(_, w)| *w == weld) {
            Some((a, _)) if a != e => {
                let same = matches!((a, e), (End::Person(x, _), End::Person(y, _)) if x == y) || matches!((a, e), (End::Car(x, _), End::Car(y, _)) if x == y) || matches!((a, e), (End::Fixed(_), End::Fixed(_)));
                if same {
                    return "that's already in one piece".into();
                }
                let (Some(pa), Some(pb)) = (self.end_pos(a), self.end_pos(e)) else { return "it's gone".into() };
                let len = if weld { 2.5 } else { (pa - pb).length().max(14.0) };
                self.add_link(Link { a, b: e, len, weld, chain: false, t: 0.0 });
                if weld { "welded".into() } else { "tied".into() }
            }
            _ => {
                self.arsenal.lab.tie = Some((e, weld));
                if weld { "to what?".into() } else { "and the other end?".into() }
            }
        }
    }

    pub(crate) fn add_link(&mut self, l: Link) {
        if self.arsenal.lab.links.len() > 24 {
            self.arsenal.lab.links.remove(0);
        }
        self.arsenal.lab.links.push(l);
    }

    /// A chain thrown round someone's legs: the other end finds a car, a post, or a friend.
    pub(crate) fn tie_up(&mut self, i: usize, at: Vec2) {
        let id = self.people.list[i].id;
        let p = &mut self.people.list[i];
        if p.gone {
            return;
        }
        p.ragdoll = true;
        p.down_t = 0.0;
        let a = End::Person(id, LFOOT);
        let car = self.vehicles.list.iter().enumerate().filter(|(_, v)| !v.gone && !v.exploded && v.state != VState::Held).map(|(i, v)| (End::Car(i, vec2(-v.facing * v.w * 0.45, 2.0)), (v.center() - at).length())).filter(|x| x.1 < 130.0).min_by(|a, b| a.1.total_cmp(&b.1));
        let friend = self.people.list.iter().filter(|p| p.id != id && !p.gone && !p.held && p.alive).map(|p| (End::Person(p.id, RFOOT), (p.chest() - at).length())).filter(|x| x.1 < 90.0).min_by(|a, b| a.1.total_cmp(&b.1));
        let post = || {
            let (x, y) = (at.x as i32, at.y as i32);
            (-80..=80).step_by(2).filter(|dx| self.world.get(x + dx, y - 2) == POST || self.world.get(x + dx + 1, y - 2) == POST).min_by_key(|dx: &i32| dx.abs()).map(|dx| (End::Fixed(vec2((x + dx) as f32, y as f32 - 2.0)), dx.abs() as f32))
        };
        let other = car.or(friend).or_else(post);
        let Some((b, _)) = other else {
            // Nothing to tie them to: just the one, wrapped up.
            self.people.list[i].broken |= 3;
            self.drop_arm(ArmK::Chain, 6, at, vec2(0.0, -60.0));
            return;
        };
        self.add_link(Link { a, b, len: 34.0, weld: false, chain: true, t: 0.0 });
        self.cues.push(Cue::Net(at));
        self.cues.push(Cue::CarHit(at));
        self.bonus_text(at - vec2(0.0, 22.0), match b {
            End::Car(..) => "MIND HOW YOU GO",
            End::Person(..) => "STAY TOGETHER",
            End::Fixed(_) => "WAIT HERE",
        }, 0xe8c890);
    }

    fn step_links(&mut self, dt: f32) {
        if dt <= 0.0 {
            return;
        }
        let mut ls = std::mem::take(&mut self.arsenal.lab.links);
        ls.retain_mut(|l| {
            l.t += dt;
            let (Some(pa), Some(pb)) = (self.end_pos(l.a), self.end_pos(l.b)) else {
                return false;
            };
            let d = pb - pa;
            let dist = d.length();
            if dist <= l.len {
                return true;
            }
            let n = d / dist.max(0.01);
            let over = dist - l.len;
            let w = |g: &Game, e: End| match e {
                End::Person(id, _) => {
                    if g.people.list.iter().any(|p| p.id == id && p.held) { 0.0 } else { 1.0 }
                }
                End::Car(i, _) => {
                    let v = &g.vehicles.list[i];
                    if v.state == VState::Held { 0.0 } else { 0.05 }
                }
                End::Fixed(_) => 0.0,
            };
            let (wa, wb) = (w(self, l.a), w(self, l.b));
            if wa + wb <= 0.0 {
                return true;
            }
            for (e, k, dir) in [(l.a, wa / (wa + wb), n), (l.b, wb / (wa + wb), -n)] {
                let mv = dir * over * k;
                match e {
                    End::Person(id, k) => {
                        let Some(p) = self.people.list.iter_mut().find(|p| p.id == id) else { continue };
                        if mv.length() < 0.01 {
                            continue;
                        }
                        if !p.ragdoll {
                            if mv.length() < 2.0 && !l.weld {
                                p.x += mv.x;
                                continue;
                            }
                            p.ragdoll = true;
                            p.down_t = 0.0;
                        }
                        p.body.asleep = false;
                        p.by_player = true;
                        let k = k.min(p.body.p.len() - 1);
                        // Pulled by that point; the rest follows. Never harder than a throw.
                        let mv = mv.clamp_length_max(18.0);
                        p.body.p[k] += mv;
                        p.body.o[k] += mv * 0.5;
                        for j in 0..p.body.p.len() {
                            if j != k {
                                p.body.p[j] += mv * 0.45;
                                p.body.o[j] += mv * 0.3;
                            }
                        }
                    }
                    End::Car(i, _) => {
                        let fixed = matches!(if e == l.a { l.b } else { l.a }, End::Fixed(_));
                        let post = if let End::Fixed(at) = if e == l.a { l.b } else { l.a } { at } else { Vec2::ZERO };
                        let v = &mut self.vehicles.list[i];
                        if fixed && v.vel.length() > 60.0 && v.state != VState::Loose {
                            // The end of the rope, at speed. Something has to give, and it's the
                            // car first and then whatever it was tied to.
                            let sp = v.vel;
                            v.by_player = true;
                            v.hurt(60.0, vec2(-sp.x * 1.1, -240.0), true);
                            v.state = VState::Loose;
                            v.av = -sp.x.signum() * 3.0;
                            self.world.blast(post.x, post.y, 5.0, 170.0, sp);
                            self.cues.push(Cue::CarHit(pa));
                            self.cues.push(Cue::Creak(post));
                            self.shake(0.4);
                            self.bonus_text(pa - vec2(0.0, 24.0), "HANDBRAKE", 0xffd060);
                            return sp.length() < 200.0;
                        }
                        if v.state == VState::Wreck {
                            v.state = VState::Loose;
                        }
                        v.pos += mv;
                        let along = v.vel.dot(dir);
                        if along < 0.0 {
                            v.vel -= dir * along * if fixed { 1.0 } else { 0.06 };
                        }
                        if fixed {
                            v.vel += mv * 6.0;
                        }
                    }
                    End::Fixed(_) => {}
                }
            }
            true
        });
        self.arsenal.lab.links = ls;
    }

    // ------------------------------------------------------------- the current

    /// Electrify whatever metal or water the cursor's on, and everything it's joined to.
    pub fn electrify(&mut self, at: Vec2) -> String {
        let (x, y) = (at.x as i32, at.y as i32);
        self.arsenal.lab.live.clear();
        self.arsenal.lab.live_car = self.vehicles.list.iter().position(|v| !v.gone && v.contains(at, 2.0));
        if self.arsenal.lab.live_car.is_none() {
            let start = (0..14).flat_map(|r| (-r..=r).flat_map(move |a| [(a, -r), (a, r), (-r, a), (r, a)])).map(|(a, b)| (x + a, y + b)).find(|(x, y)| conducts(self.world.get(*x, *y)));
            let Some(s) = start else { return "needs metal, or something wet".into() };
            let mut q = std::collections::VecDeque::from([s]);
            let live = &mut self.arsenal.lab.live;
            live.insert(s);
            while let Some((x, y)) = q.pop_front() {
                if live.len() >= 6000 {
                    break;
                }
                for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)] {
                    let c = (x + a, y + b);
                    if conducts(self.world.get(c.0, c.1)) && live.insert(c) {
                        q.push_back(c);
                    }
                }
            }
        }
        self.arsenal.lab.live_t = 7.0;
        self.cues.push(Cue::Lightning(at));
        "live".into()
    }

    fn step_current(&mut self, dt: f32) {
        self.arsenal.lab.live_t -= dt;
        if self.tick % 5 != 0 || dt <= 0.0 {
            return;
        }
        let lab = &self.arsenal.lab;
        let car = lab.live_car.and_then(|i| self.vehicles.list.get(i));
        let mut shocked = Vec::new();
        for (i, p) in self.people.list.iter().enumerate() {
            if p.gone || (p.body.p[CHEST].x - self.cam.x).abs() > 700.0 {
                continue;
            }
            let touch = |q: Vec2| {
                let (x, y) = (q.x as i32, q.y as i32);
                (-2..=2).any(|a| (-2..=2).any(|b| lab.live.contains(&(x + a, y + b)))) || car.map(|v| v.contains(q, 3.0)).unwrap_or(false)
            };
            if let Some(q) = p.body.p.iter().take(NP).copied().find(|q| touch(*q)) {
                shocked.push((i, q));
            }
        }
        for (i, q) in shocked {
            let wet = self.people.list[i].wet > 0.0;
            let j = vec2(self.arsenal.dice.0.sym() * 150.0, -90.0 - self.arsenal.dice.0.f() * 120.0);
            let live = self.people.list[i].alive;
            self.harm(i, q, j, if live { if wet { 16.0 } else { 8.0 } } else { 0.0 }, How::Power);
            let p = &mut self.people.list[i];
            p.ragdoll = true;
            p.down_t = 0.0;
            p.char_k = (p.char_k + 0.05).min(1.0);
            // Every muscle at once.
            for k in [LHAND, RHAND, LFOOT, RFOOT, HEAD] {
                let v = vec2(self.arsenal.dice.0.sym() * 260.0, self.arsenal.dice.0.sym() * 260.0);
                p.body.o[k] -= v * DT;
            }
            if self.arsenal.dice.0.chance(0.12) && !wet {
                p.burning = p.burning.max(1.5);
            }
            if self.tick % 15 == 0 {
                self.cues.push(Cue::Lightning(q));
            }
        }
        if self.arsenal.lab.live_t <= 0.0 {
            self.arsenal.lab.live.clear();
            self.arsenal.lab.live_car = None;
        }
    }

    // ------------------------------------------------------------- stopped time

    /// A tick with time stopped: you, what you break and what you put down, and nobody else.
    /// Whatever you do to them they'll find out about when it starts again.
    pub(crate) fn step_frozen(&mut self, inp: &Input) {
        self.input_actions(inp);
        let mut cues = std::mem::take(&mut self.cues);
        let mut strikes = std::mem::take(&mut self.strikes);
        strikes.clear();
        self.player.step(&mut self.world, inp, DT, &mut strikes, &mut cues);
        self.cues = cues;
        if self.player.disguised && (!strikes.is_empty() || self.player.flying || self.player.grab_req) {
            self.reveal();
        }
        for s in strikes.iter() {
            self.resolve(*s);
        }
        self.strikes = strikes;
        self.held_requests();
        self.step_held(DT);
        self.step_arsenal(inp, 0.0);
        self.step_fx(DT);
        self.update_camera(DT);
    }

    // ------------------------------------------------------------- the mop

    /// Everything that isn't the town: bodies, blood, bits, wrecks.
    pub fn mop(&mut self) {
        let keep = if let Held::Person(i) = self.player.held { Some(i) } else { None };
        for (i, p) in self.people.list.iter_mut().enumerate() {
            if Some(i) != keep && !p.gone && (!p.alive || p.ragdoll && p.role == Role::Civ && p.body.cut.iter().any(|c| *c)) {
                p.alive = false;
                p.gone = true;
                p.counted = true;
            }
        }
        self.people.limbs.clear();
        self.world.parts.clear();
        self.pickups.clear();
        self.arsenal.loose.retain(|l: &Loose| !matches!(l.lodged, super::arsenal::Lodged::Body { .. }));
        self.arsenal.lab.links.clear();
        self.arsenal.lab.tie = None;
        self.arsenal.lab.live.clear();
        self.arsenal.lab.live_t = 0.0;
        if self.player.held == Held::None {
            for v in self.vehicles.list.iter_mut() {
                v.gone |= v.exploded || v.state == VState::Wreck;
            }
        }
        self.world.stain.iter_mut().for_each(|s| *s = 0);
        for i in 0..self.world.mat.len() {
            if matches!(self.world.mat[i], BLOOD | GORE | FIRE | SMOKE | ASH) {
                let (x, y) = (i as i32 % self.world.w, i as i32 / self.world.w);
                self.world.set(x, y, AIR);
            }
        }
        self.player.bloody = 0.0;
    }
}
