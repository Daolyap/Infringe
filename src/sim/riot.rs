//! People with sides. Anyone with a `Person::side` can be set on anyone with a different one
//! (`Person::fight`): they square up, punch, grab, throw and stamp, on the same bodies, blood and
//! nerve everybody else has. `Game::start_riot` begins one anywhere. In the prison, breaking a
//! lock box or a cell door lets people out who've been waiting to.

use super::body::*;
use super::game::*;
use super::maps::metro::floor_at;
use super::maps::plan::*;
use super::mat::*;
use super::people::*;
use super::world::*;
use super::Cue;
use crate::sim::gen::District;
use macroquad::math::{vec2, Vec2};

/// The rioters' side, and the other one.
pub const RIOTERS: u8 = 1;
pub const OFFICERS: u8 = 2;
/// The kits: what they're dressed as.
pub const JUMPSUIT: u8 = 1;
pub const WHITES: u8 = 2;
pub const SHIELD: u8 = 3;
/// `Brawl::foe` when it's you.
pub const YOU: u32 = u32::MAX;

/// What someone's doing about somebody else.
#[derive(Clone, Copy, Debug, Default)]
pub struct Brawl {
    /// The id of who they're fighting (0: nobody yet; `YOU`).
    pub foe: u32,
    /// Seconds until they'll swing again, and into the swing they're on (0: not swinging).
    pub cool: f32,
    pub swing: f32,
    /// This swing: 0 a jab, 1 a haymaker, 2 a grab and throw, 3 a boot.
    pub kind: u8,
    look: f32,
    idle: f32,
}

const SWING: f32 = 0.3;

/// State for one descent (`Game::riot`).
#[derive(Clone, Default)]
pub struct Riot {
    pub on: bool,
    pub t: f32,
    /// Dead by side since it began: (rioters, officers).
    pub dead: (u32, u32),
    /// Riots so far.
    pub n: u32,
    at: Vec2,
    quiet: f32,
    squad: f32,
    shout: f32,
    counted: Vec<u32>,
    /// Blasts this tick, for the locks: (where, how wide, how hard).
    pub blasts: Vec<(Vec2, f32, f32)>,
}

const CRIES: [&str; 8] = ["COME ON THEN!", "THAT'S FOR THE PORRIDGE", "RIOT!", "TWENTY YEARS!", "HAVE SOME!", "WHOSE WING?", "NOT THE FACE", "LOCK THIS DOWN"];

fn foes(a: u8, b: u8) -> bool {
    a != 0 && b != 0 && a != b
}

impl Person {
    /// Give someone a side and set them on it.
    pub fn enlist(&mut self, side: u8) {
        self.side = side;
        if self.standing() {
            self.fight = Some(Brawl { cool: 0.2 + (self.id % 7) as f32 * 0.09, ..Default::default() });
            self.act = Act::Pursue;
        }
    }

    /// Had enough: back to being a person in the way, and running.
    fn break_off(&mut self, from: Vec2) {
        self.fight = None;
        self.danger = from;
        self.fear = self.fear.max(2.4);
        self.t = 5.0;
        self.act = if self.role.is_force() { Act::Pursue } else if self.id % 3 == 0 { Act::Cower } else { Act::Flee };
    }
}

impl People {
    /// One tick of somebody in a brawl.
    pub(crate) fn step_brawler(&mut self, i: usize, w: &mut World, ctx: &Ctx, cues: &mut Vec<Cue>, out: &mut Vec<PEvent>) {
        let dt = ctx.dt;
        let me = &self.list[i];
        let Some(mut b) = me.fight else { return };
        let (chest, side, id) = (me.chest(), me.side, me.id);
        b.cool -= dt;
        b.look -= dt;
        // You, as you are. Some have wanted a go at something this size all their lives.
        let to_you = ctx.player - chest;
        let see_you = ctx.monster && to_you.length() < 210.0 && w.line_of_sight(chest - vec2(0.0, 6.0), ctx.player);
        let force = me.role.is_force();
        let mood = hash_pair(id, 77) % 4;
        if see_you && b.foe != YOU {
            if force || mood == 0 {
                self.list[i].break_off(ctx.player);
                return;
            }
            if mood != 1 || to_you.length() < 60.0 {
                b.foe = YOU;
                b.swing = 0.0;
            }
        }
        if b.foe == YOU && (!ctx.monster || to_you.length() > 330.0) {
            b.foe = 0;
        }
        let me = &self.list[i];
        if me.morale <= 0.0 || me.hp < me.max_hp * 0.22 || me.burning > 0.0 {
            let from = if b.foe == YOU { ctx.player } else { chest + vec2(me.facing * 20.0, 0.0) };
            self.list[i].break_off(from);
            return;
        }
        // Who to hit.
        let mut foe = if b.foe == 0 || b.foe == YOU { None } else { self.list.iter().position(|p| p.id == b.foe) };
        if let Some(j) = foe {
            let f = &self.list[j];
            if f.gone || !f.alive || f.held || !foes(side, f.side) || (f.chest() - chest).length() > 300.0 {
                foe = None;
            }
        }
        if b.foe != YOU && b.look <= 0.0 && b.swing <= 0.0 {
            b.look = 0.45;
            let mut best: Option<(usize, f32)> = None;
            for (j, f) in self.list.iter().enumerate() {
                if !f.alive || f.gone || f.held || !foes(side, f.side) || f.ride.is_some() {
                    continue;
                }
                let d = f.chest() - chest;
                if d.x.abs() > 460.0 {
                    continue;
                }
                // Level ground first; the beaten and the running last; no scrums.
                let crowd = (hash_pair(id, f.id) % 40) as f32;
                let cost = d.x.abs() + d.y.abs() * 5.0 + crowd + if f.ragdoll { 70.0 } else { 0.0 } + if f.fight.is_none() { 60.0 } else { 0.0 };
                if best.map(|b| cost < b.1).unwrap_or(true) {
                    best = Some((j, cost));
                }
            }
            foe = best.map(|b| b.0);
        }
        if foe.is_none() && b.foe != YOU && ctx.monster && mood >= 2 && to_you.length() < 320.0 {
            // Nobody else left. There's you.
            b.foe = YOU;
        }
        b.foe = if b.foe == YOU { YOU } else { foe.map(|j| self.list[j].id).unwrap_or(0) };
        let target = if b.foe == YOU { Some(ctx.player) } else { foe.map(|j| self.list[j].chest()) };
        let Some(at) = target else {
            // Nobody left to hit.
            b.idle += dt;
            let p = &mut self.list[i];
            p.fight = if b.idle > 2.5 { None } else { Some(b) };
            if p.fight.is_none() {
                p.act = Act::Idle;
                p.t = 1.5;
                p.fear = p.fear.min(0.4);
            }
            p.vx = 0.0;
            p.phase += dt * 8.0;
            let args = PoseArgs { root: vec2(p.x, p.y), facing: p.facing, phase: p.phase, pose: Pose::Panic, aim: vec2(p.facing, 0.0), breathe: 0.0 };
            p.body.pose(&args, Vec2::ZERO, false);
            return;
        };
        let d = at - chest;
        // Room to swing: no more than three deep in one spot, the newcomers hang back.
        let crowd = self.list.iter().filter(|p| p.fight.is_some() && p.id < id && p.alive && !p.gone && (p.chest().x - chest.x).abs() < 9.0 && (p.y - chest.y).abs() < 40.0).count();
        let down = foe.map(|j| self.list[j].ragdoll).unwrap_or(false);
        let reach = if down { 10.0 } else { 15.0 };
        let level = d.y.abs() < 26.0;
        let p = &mut self.list[i];
        let mut speed = 0.0;
        let mut pose = Pose::Fists;
        let mut aim = vec2(p.facing, 0.0);
        if b.swing > 0.0 {
            let before = b.swing;
            b.swing += dt;
            let u = (b.swing / SWING).min(1.0);
            pose = Pose::Swing;
            let club = matches!(p.kit, WHITES | SHIELD);
            aim = if b.kind == 3 {
                vec2(p.facing * 0.3, 1.0)
            } else if club || b.kind == 1 {
                // Overhead: a baton, or a big slow right.
                Vec2::from_angle(-2.3 + 2.6 * (u * 1.6).min(1.0)) * vec2(p.facing, 1.0)
            } else {
                vec2(p.facing * if u < 0.35 { -0.5 } else { 1.0 }, -0.1)
            };
            if before < SWING * 0.45 && b.swing >= SWING * 0.45 && level && d.x.abs() < reach + 12.0 {
                let dir = if d.x >= 0.0 { 1.0 } else { -1.0 };
                p.fight = Some(b);
                self.land(i, foe, dir, b.kind, at, w, cues, out);
            }
            if b.swing >= SWING {
                b.swing = 0.0;
                b.cool = self.rng.range(0.3, 0.85);
            }
        } else if !level {
            // Another landing.
            let g = p.via_stairs(w, at);
            if p.ride.is_some() {
                p.fight = Some(b);
                return;
            }
            p.facing = if g.x >= p.x { 1.0 } else { -1.0 };
            speed = 84.0;
            pose = Pose::Run;
        } else if d.x.abs() > reach {
            p.facing = d.x.signum();
            speed = if d.x.abs() > 50.0 { 92.0 } else { 46.0 };
            pose = if d.x.abs() > 50.0 { Pose::Run } else { Pose::Fists };
        } else {
            p.facing = if d.x == 0.0 { p.facing } else { d.x.signum() };
            if d.x.abs() < 8.0 && !down {
                speed = -30.0;
            }
            if b.cool <= 0.0 {
                let r = self.rng.f();
                b.kind = if down { 3 } else if r < 0.09 { 2 } else if r < 0.32 { 1 } else { 0 };
                b.swing = 0.001;
                cues.push(Cue::Whoosh(chest));
            }
        }
        let p = &mut self.list[i];
        if crowd >= 3 && b.swing <= 0.0 && level {
            speed = if crowd >= 5 { -46.0 } else { -24.0 };
            pose = Pose::Fists;
        }
        let speed = if p.broken & 3 != 0 { speed * 0.42 } else { speed };
        let stuck = tread(p, w, speed, dt);
        if stuck && speed > 0.0 && b.foe != YOU {
            // A wall between them: someone else, then. Long enough of that and they give it up.
            b.foe = 0;
            b.idle += dt;
            if b.idle > 6.0 {
                p.fight = None;
                p.act = Act::Idle;
                p.t = 2.0;
                return;
            }
        }
        p.fight = Some(b);
        if p.ragdoll {
            return;
        }
        p.phase += dt * (speed.abs() * 0.16 + 3.0);
        let args = PoseArgs { root: vec2(p.x, p.y), facing: p.facing, phase: p.phase, pose, aim, breathe: 0.0 };
        p.body.pose(&args, vec2(p.vx, 0.0), false);
    }

    /// The blow lands.
    fn land(&mut self, i: usize, foe: Option<usize>, dir: f32, kind: u8, at: Vec2, w: &mut World, cues: &mut Vec<Cue>, out: &mut Vec<PEvent>) {
        let (kit, id, side) = (self.list[i].kit, self.list[i].id, self.list[i].side);
        let club = matches!(kit, WHITES | SHIELD);
        let Some(j) = foe else {
            out.push(PEvent::Blow { at, dir, dmg: if club { 4.0 } else { 2.5 } * if kind == 1 { 1.8 } else { 1.0 } });
            return;
        };
        let was = self.method;
        self.method = How::Punch;
        let r = self.rng.f();
        let f = &self.list[j];
        let shield = f.kit == SHIELD && !f.ragdoll && f.facing * dir < 0.0;
        let b = &f.body;
        let k = if shield { 0.35 } else { 1.0 } * if club { 1.35 } else { 1.0 };
        let (spot, imp, dmg) = match kind {
            // A boot to somebody on the floor.
            3 => (b.p[if r < 0.5 { HEAD } else { CHEST }], vec2(dir * 150.0, -30.0), 9.0 + r * 6.0),
            // Round the neck and over.
            2 => (b.p[CHEST], vec2(dir * 340.0, -270.0), 6.0),
            1 => (b.p[HEAD], vec2(dir * (70.0 + 170.0 * r), -60.0), (13.0 + 7.0 * r) * k),
            // Low with a baton: the knee.
            _ if club && r < 0.1 => (b.p[RKNEE], vec2(dir * 280.0, 20.0), 22.0 * k),
            _ if r < 0.45 => (b.p[HEAD], vec2(dir * 70.0, -10.0), (6.0 + 6.0 * r) * k),
            _ => (b.p[CHEST], vec2(dir * 60.0, 0.0), (5.0 + 5.0 * r) * k),
        };
        // One in five of the inmates has been sharpening something.
        let shank = kit == JUMPSUIT && id % 5 == 0 && kind < 2 && !shield;
        let (spot, dmg) = if shank { (b.p[PELVIS].lerp(b.p[CHEST], 0.4), dmg + 9.0) } else { (spot, dmg) };
        self.hurt(j, spot, imp, dmg, w, cues, false);
        self.method = was;
        cues.push(if shield { Cue::CarHit(spot) } else if kind == 1 || kind == 3 { Cue::PunchHeavy(spot) } else { Cue::Punch(spot) });
        if dmg > 11.0 && !shield {
            w.spray_blood(spot, vec2(dir, -0.4), 5, 130.0);
        }
        let f = &mut self.list[j];
        if shank {
            f.bleed = f.bleed.max(7.0);
            f.blood -= 9.0;
        }
        // Hurt by the other side isn't frightened out of it, not yet.
        f.fear = f.fear.min(0.7);
        f.vx += dir * 50.0;
        if f.standing() && f.fight.is_none() && f.morale > 0.2 && f.hp > f.max_hp * 0.3 {
            f.enlist(if f.side == 0 { if side == RIOTERS { OFFICERS } else { RIOTERS } } else { f.side });
        }
        if let Some(q) = &mut f.fight {
            if q.foe != YOU && q.swing <= 0.0 {
                q.foe = id;
            }
            q.cool = q.cool.max(0.12);
        }
        if kind == 2 {
            // Over, and into whoever's behind them.
            let c = self.list[j].body.p[CHEST];
            let next = self.list.iter().position(|p| p.id != id && p.standing() && p.side != 0 && p.side != side && (p.chest().x - c.x) * dir > 2.0 && (p.chest().x - c.x) * dir < 30.0 && (p.chest().y - c.y).abs() < 20.0);
            if let Some(n) = next {
                let at = self.list[n].chest();
                self.hurt(n, at, vec2(dir * 210.0, -90.0), 4.0, w, cues, false);
            }
        }
        // Your own going down next to you.
        if !self.list[j].alive {
            let (dead, at) = (self.list[j].side, self.list[j].body.p[CHEST]);
            for p in self.list.iter_mut().filter(|p| p.alive && p.side != 0 && (p.chest() - at).length() < 130.0) {
                p.morale += if p.side == dead { -0.13 } else { 0.05 };
            }
        }
    }
}

fn hash_pair(a: u32, b: u32) -> u32 {
    let h = a.wrapping_mul(0x9E37_79B9) ^ b.wrapping_mul(0x85EB_CA6B);
    (h ^ h >> 15).wrapping_mul(0x2C1B_3C6D) >> 9
}

/// On foot, one tick: kerbs up to five cells, walls stop you, nothing underfoot and you fall.
/// Returns whether something's in the way.
fn tread(p: &mut Person, w: &World, speed: f32, dt: f32) -> bool {
    let want = speed * p.facing;
    p.vx += (want - p.vx) * (dt * 10.0).min(1.0);
    let nx = p.x + p.vx * dt;
    let s = if p.vx >= 0.0 { 1.0 } else { -1.0 };
    let ahead = (nx + s * 3.0) as i32;
    let (mut blocked, mut up) = (false, 0);
    for yy in 1..(p.body.height() as i32 - 2) {
        if w.walk_blocked(ahead, p.y as i32 - yy) {
            if yy <= 5 {
                up = yy;
            } else {
                blocked = true;
                break;
            }
        }
    }
    if p.indoors && (nx < p.xmin || nx > p.xmax) {
        blocked = true;
    }
    if blocked {
        p.vx = 0.0;
    } else {
        p.y -= up as f32;
        p.x = nx;
    }
    if !w.walk_blocked(p.x as i32, p.y as i32) {
        if let Some(g) = w.surface_below(p.x as i32, p.y as i32, 5) {
            p.y = g as f32;
        } else {
            p.ragdoll = true;
            p.down_t = 0.0;
            let v = vec2(p.vx, 0.0);
            for k in 0..p.body.p.len() {
                p.body.o[k] = p.body.p[k] - v * crate::DT;
            }
        }
    }
    blocked
}

impl Game {
    /// The people a map casts itself: inmates, officers, the governor, engineers.
    pub(crate) fn people_the_map(&mut self) {
        for e in std::mem::take(&mut self.world.plan.cast) {
            let i = self.hire(e.job, vec2(e.x, e.y));
            let p = &mut self.people.list[i];
            p.xmin = e.xmin;
            p.xmax = e.xmax;
            p.indoors = e.xmin > 0.0;
        }
    }

    /// Somebody with a job, dressed for it.
    pub fn hire(&mut self, job: Job, at: Vec2) -> usize {
        let role = if job == Job::TowerGuard { Role::Armed } else { Role::Civ };
        let i = self.people.spawn(role, at.x, at.y);
        let p = &mut self.people.list[i];
        p.xmax = self.world.w as f32 - 30.0;
        p.xmin = 30.0;
        match job {
            Job::Inmate => {
                p.kit = JUMPSUIT;
                p.side = RIOTERS;
                // Two colours of jumpsuit: one lot shrank.
                p.shirt = if p.id % 3 == 0 { 0x9a9a92 } else { 0xc8642a };
                p.pants = if p.id % 3 == 0 { 0x82827c } else { 0xb45824 };
                p.hairstyle = if p.id % 2 == 0 { 0 } else { p.hairstyle };
                p.max_hp = 62.0;
                p.called = true;
                p.film_k = 1.0;
            }
            Job::Officer => {
                p.kit = WHITES;
                p.side = OFFICERS;
                p.shirt = 0xe6e8ea;
                p.pants = 0x1a1c22;
                p.max_hp = 82.0;
                p.film_k = 1.0;
            }
            Job::Governor => {
                p.side = OFFICERS;
                p.shirt = 0x3a3440;
                p.pants = 0x2c2832;
                p.hair = 0xb0b0b0;
                p.film_k = 1.0;
            }
            Job::Engineer => {
                p.shirt = 0xe07a20;
                p.pants = 0x24344a;
                p.film_k = 1.0;
            }
            Job::TowerGuard => p.ammo = 30,
        }
        p.hp = p.max_hp.max(p.hp);
        i
    }

    /// Start a brawl at `at` with up to `n` in it: whoever's there with a side already, and as
    /// many more as it takes. In the street it's a crowd against the riot police. Returns how
    /// many are in it.
    pub fn start_riot(&mut self, at: Vec2, n: usize) -> usize {
        let prison = self.district == District::Prison;
        let mut sides = [0usize; 2];
        let mut near: Vec<(f32, usize)> = self.people.list.iter().enumerate().filter(|(_, p)| p.standing() && !p.held && p.side != 0 && (p.chest() - at).length() < 460.0).map(|(i, p)| ((p.chest() - at).length(), i)).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, i) in near.into_iter().take(n) {
            let p = &mut self.people.list[i];
            sides[(p.side == OFFICERS) as usize] += 1;
            if p.fight.is_none() {
                p.enlist(p.side);
            }
        }
        // Make up the numbers: rioters from one side, the other lot from the other.
        let half = n / 2;
        let way = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
        for (s, have) in sides.iter_mut().enumerate() {
            let mut k = 0;
            while *have < half && k < half * 3 {
                k += 1;
                let x = at.x + way * if s == 0 { 1.0 } else { -1.0 } * (16.0 + 11.0 * k as f32) + self.rng.sym() * 4.0;
                let Some(f) = floor_at(&self.world, vec2(x.clamp(40.0, self.world.w as f32 - 40.0), at.y)) else { continue };
                let i = if prison {
                    self.hire(if s == 0 { Job::Inmate } else { Job::Officer }, f)
                } else {
                    let i = self.people.spawn(if s == 0 { Role::Civ } else { Role::Police }, f.x, f.y);
                    let p = &mut self.people.list[i];
                    p.xmax = self.world.w as f32 - 30.0;
                    p.xmin = 30.0;
                    p.kit = if s == 0 { 0 } else { SHIELD };
                    p.max_hp = if s == 0 { 60.0 } else { 80.0 };
                    p.hp = p.max_hp;
                    i
                };
                self.people.list[i].enlist(if s == 0 { RIOTERS } else { OFFICERS });
                *have += 1;
            }
        }
        let total = sides[0] + sides[1];
        if total < 2 {
            return total;
        }
        if !self.riot.on {
            // The already dead don't count towards this one.
            let counted = self.people.list.iter().filter(|p| !p.alive).map(|p| p.id).collect();
            self.count("riots", 1.0);
            self.riot = Riot { on: true, n: self.riot.n + 1, counted, ..Default::default() };
            self.cues.push(Cue::Scream(at, false));
            self.bonus_text(at - vec2(0.0, 40.0), "RIOT", 0xff8040);
            self.news.push(if prison { "DREADNOUGHT DISTURBANCE: 'CONTAINED', SAYS MAN ON ROOF" } else { "UNREST: POLICE 'FACILITATING A LIVELY EXCHANGE OF VIEWS'" }.into());
        }
        self.riot.at = at;
        total
    }

    /// Let a wing out (255: all of them).
    pub fn open_wing(&mut self, wing: u8) {
        let mut n = 0;
        let you = self.player.m.pos;
        for c in self.world.plan.cells.iter_mut() {
            if (wing == 255 || c.wing == wing) && c.open <= 0.0 && c.fuse < 0.0 {
                c.fuse = 0.25 + (c.at - you).length() / 320.0;
                n += 1;
            }
        }
        for b in self.world.plan.boxes.iter_mut() {
            if wing == 255 || b.wing == wing {
                b.broken = true;
            }
        }
        if n > 0 {
            let name = self.world.plan.wings.get(wing as usize).map(|w| w.2.clone()).unwrap_or("EVERY WING".into());
            self.banner = Some((format!("{} IS OPEN", name), "They've been waiting for somebody to do that.".into(), 3.0));
            self.cues.push(Cue::PowerDown(you));
            self.stats.souls += 3;
            self.style.add_bonus(100.0);
        }
    }

    /// Blows and blasts land on the doors and lock boxes, which are in the wall behind you.
    fn hit_locks(&mut self) {
        let blasts = std::mem::take(&mut self.riot.blasts);
        if self.world.plan.cells.is_empty() {
            return;
        }
        let hits: Vec<(Vec2, f32, f32)> = self.strikes.iter().filter(|s| s.dmg > 0.0 || s.cell_p > 60.0).map(|s| (s.at, s.r, s.dmg.max(s.cell_p * 0.15))).chain(blasts).collect();
        for (at, r, dmg) in hits {
            let mut open = None;
            for b in self.world.plan.boxes.iter_mut().filter(|b| !b.broken) {
                if (b.at - at).length() < r + 9.0 {
                    b.broken = true;
                    open = Some((b.wing, b.at));
                }
            }
            if let Some((wing, p)) = open {
                self.cues.push(Cue::Smash(p, 0.6));
                for _ in 0..24 {
                    let v = Vec2::from_angle(self.rng.f() * 6.28) * self.rng.range(40.0, 220.0);
                    self.world.parts_push(Particle { x: p.x, y: p.y, vx: v.x, vy: v.y - 60.0, col: 0xa0d0ff, kind: PK::Spark, mat: AIR, life: 0.3 + self.rng.f() * 0.4, size: 1 });
                }
                self.open_wing(wing);
            }
            for c in self.world.plan.cells.iter_mut().filter(|c| c.open <= 0.0 && c.fuse < 0.0) {
                let mid = c.at - vec2(0.0, 16.0);
                if (mid.x - at.x).abs() < r + 6.0 && (mid.y - at.y).abs() < r + 14.0 {
                    c.hp -= dmg;
                    self.cues.push(Cue::CarHit(mid));
                    if c.hp <= 0.0 {
                        c.fuse = 0.0;
                    }
                }
            }
        }
    }

    pub(crate) fn step_riot(&mut self, dt: f32) {
        if self.cinematic {
            return;
        }
        self.hit_locks();
        // Doors on their way open, and who's behind them.
        let mut out = Vec::new();
        for c in self.world.plan.cells.iter_mut() {
            if c.fuse >= 0.0 && c.open <= 0.0 {
                c.fuse -= dt;
                if c.fuse <= 0.0 {
                    c.open = 0.01;
                    out.push((c.at, c.occupied));
                    c.occupied = false;
                }
            } else if c.open > 0.0 && c.open < 1.0 {
                c.open = (c.open + dt * 3.0).min(1.0);
            }
        }
        if !out.is_empty() {
            self.cues.push(Cue::CarHit(out[0].0));
            let mut at = None;
            for (p, occupied) in out {
                if occupied {
                    if let Some(f) = floor_at(&self.world, p) {
                        let i = self.hire(Job::Inmate, f);
                        self.people.list[i].enlist(RIOTERS);
                        at = Some(p);
                    }
                }
            }
            if let Some(p) = at {
                self.spark(p);
            }
        }
        // An officer dead in front of the men he's locked up.
        if !self.riot.on && self.tick % 10 == 0 && !self.world.plan.cells.is_empty() {
            let you = self.player.chest();
            let list = &self.people.list;
            let spark = list.iter().filter(|p| !p.alive && p.by_player && p.side == OFFICERS && p.down_t < 1.0 && (p.body.p[CHEST] - you).length() < 260.0).map(|p| p.body.p[CHEST]).find(|c| list.iter().filter(|q| q.standing() && q.side == RIOTERS && (q.chest() - *c).length() < 220.0).count() >= 3);
            if let Some(c) = spark {
                self.bonus_text(c - vec2(0.0, 34.0), "THAT DID IT", 0xff8040);
                self.start_riot(c, 24);
            }
        }
        // Not fighting anybody, and then they see you. Half of them don't run.
        if self.tick % 15 == 0 && !self.player.disguised && self.player.alive() {
            let you = self.player.chest();
            for k in 0..self.people.list.len() {
                let p = &self.people.list[k];
                if p.kit == 0 || p.side == 0 || p.role.is_force() || p.fight.is_some() || !p.standing() || p.held || p.hp < p.max_hp * 0.55 || p.morale < 0.3 || hash_pair(p.id, 77) % 4 < 2 {
                    continue;
                }
                if (p.chest() - you).length() < 190.0 && self.world.line_of_sight(p.chest() - vec2(0.0, 6.0), you) {
                    let side = p.side;
                    let p = &mut self.people.list[k];
                    p.enlist(side);
                    if let Some(f) = &mut p.fight {
                        f.foe = YOU;
                    }
                }
            }
        }
        self.step_searchlights(dt);
        if !self.riot.on {
            return;
        }
        self.riot.t += dt;
        self.riot.shout -= dt;
        if self.tick % 15 != 0 {
            return;
        }
        let mut in_it = [0usize; 2];
        for p in self.people.list.iter() {
            if p.standing() && p.fight.is_some() {
                in_it[(p.side == OFFICERS) as usize] += 1;
            }
            if !p.alive && p.side != 0 && !self.riot.counted.contains(&p.id) {
                self.riot.counted.push(p.id);
                if p.side == RIOTERS {
                    self.riot.dead.0 += 1;
                } else {
                    self.riot.dead.1 += 1;
                }
            }
        }
        let all = in_it[0] + in_it[1];
        if self.riot.shout <= 0.0 && all > 3 {
            self.riot.shout = self.rng.range(1.6, 3.4);
            let cam = self.cam.x;
            let k = self.rng.int(0, 8) as usize;
            let heads: Vec<Vec2> = self.people.list.iter().filter(|p| p.standing() && p.fight.is_some() && (p.x - cam).abs() < 260.0).map(|p| p.head()).collect();
            if !heads.is_empty() {
                let cry = CRIES[self.rng.int(0, 8) as usize];
                self.bonus_text(heads[k % heads.len()] - vec2(0.0, 10.0), cry, 0xe8e4d8);
            }
        }
        // Control and Restraint: shields, two at a time, in through the end doors until it's even.
        self.riot.squad -= 0.25;
        if self.district == District::Prison && self.riot.t < 32.0 && self.riot.squad <= 0.0 && in_it[1] * 10 < in_it[0] * 7 && all < 46 {
            self.riot.squad = 2.2;
            let at = self.riot.at;
            let wing = self.world.plan.wings.iter().find(|w| at.x > w.0 && at.x < w.1).map(|w| (w.0 + 20.0, w.1 - 20.0)).unwrap_or((at.x - 150.0, at.x + 150.0));
            // Whichever end's nearer the trouble.
            let floor = self.people.list.iter().filter(|p| p.standing() && p.fight.is_some() && p.side == RIOTERS && p.x > wing.0 && p.x < wing.1).map(|p| vec2(p.x, p.y)).nth((self.tick / 15) as usize % in_it[0].max(1));
            let spot = floor.unwrap_or(at);
            let x = if spot.x - wing.0 < wing.1 - spot.x { wing.0 } else { wing.1 };
            for k in 0..2 {
                if let Some(f) = floor_at(&self.world, vec2(x + k as f32 * 9.0, spot.y - 8.0)) {
                    let i = self.hire(Job::Officer, f);
                    let p = &mut self.people.list[i];
                    p.kit = SHIELD;
                    p.shirt = 0x232838;
                    p.max_hp = 96.0;
                    p.hp = 96.0;
                    p.enlist(OFFICERS);
                }
            }
        }
        // It wears itself out.
        if self.riot.t > 45.0 {
            for p in self.people.list.iter_mut().filter(|p| p.fight.is_some()) {
                p.morale -= 0.03;
            }
        }
        self.riot.quiet = if in_it[0] == 0 || in_it[1] == 0 { self.riot.quiet + 0.25 } else { 0.0 };
        if self.riot.quiet > 4.0 {
            self.riot.on = false;
            for p in self.people.list.iter_mut().filter(|p| p.fight.is_some()) {
                p.fight = None;
                p.act = if p.role.is_force() { Act::Pursue } else { Act::Idle };
                p.t = 2.0;
            }
            let (a, b) = self.riot.dead;
            self.news.push(if self.district == District::Prison { format!("RIOT OVER: {} INMATES, {} OFFICERS 'WILL NOT BE COMMENTING'", a, b) } else { format!("UNREST SUBSIDES. {} FEWER OPINIONS", a + b) });
        }
    }

    /// Someone's out: whoever's within earshot joins in.
    fn spark(&mut self, at: Vec2) {
        if !self.riot.on {
            self.start_riot(at, 14);
        } else {
            self.riot.at = at;
        }
        for p in self.people.list.iter_mut().filter(|p| p.standing() && p.side != 0 && p.fight.is_none() && !p.role.is_force() && (p.chest() - at).length() < 260.0) {
            p.enlist(p.side);
        }
    }

    /// The towers' lamps, going over the yard. Under one, as you are, you're seen.
    fn step_searchlights(&mut self, dt: f32) {
        if self.world.plan.lights.is_empty() {
            return;
        }
        let you = self.player.chest();
        let monster = !self.player.disguised && self.player.alive();
        let hunting = self.heat.stars > 0 && self.heat.unseen < 6.0;
        let mut seen = None;
        for k in 0..self.world.plan.lights.len() {
            let l = self.world.plan.lights[k];
            if !self.searching(&l) {
                self.world.plan.lights[k].seen = 0.0;
                continue;
            }
            let d = you - l.at;
            let to = d.y.atan2(d.x);
            let near = d.length() < 520.0;
            let phase = l.phase + dt * 0.45;
            // Straight down is PI/2; it sweeps either side of that.
            let want = if hunting && near && monster && to > 0.2 && to < 2.95 { to } else { 1.57 + phase.sin() * 1.02 };
            let ang = l.ang + (want - l.ang).clamp(-1.1 * dt, 1.1 * dt);
            let hit = near && monster && (to - ang).abs() < 0.075 && self.world.line_of_sight(l.at + d.normalize_or_zero() * 14.0, you);
            let m = &mut self.world.plan.lights[k];
            let before = m.seen;
            m.phase = phase;
            m.ang = ang;
            m.seen = if hit { m.seen + dt } else { (m.seen - dt).max(0.0) };
            if hit && m.seen > 0.25 {
                seen = Some(before <= 0.25);
            }
        }
        if let Some(first) = seen {
            self.heat.seen(you);
            if first {
                self.bonus_text(you - vec2(0.0, 40.0), "IN THE LIGHT", 0xfff0c0);
                self.cues.push(Cue::Reach(you));
            }
        }
        let p = self.player.m.pos;
        if self.world.plan.boxes.iter().any(|b| !b.broken && (b.at.x - p.x).abs() < 120.0 && (b.at.y - p.y).abs() < 60.0) {
            self.tip(tip::LOCKS, "The red box holds every door on this wing. Hit it, and see who comes out.");
        }
    }

    /// Is this lamp up and looking? Only after dark, or when there's something to look for.
    pub fn searching(&self, l: &Search) -> bool {
        (!(6.5..19.5).contains(&self.hour) || self.heat.stars > 0) && self.lamp_lit(l.at)
    }
}
