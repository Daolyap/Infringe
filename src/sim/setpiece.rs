//! The set pieces: the big things a mission is built round. A tram you stop with your body, an
//! airliner you steer into a tower, a Ferris wheel rolled down the promenade, a walking machine
//! with knees to break. Each is a `Big` in `Game::bigs`; what you do to it is counted in
//! `Game::tally`, which a stage's goals read (`Goal::Do`). Stages start things with `ACTIONS`.
//!
//! Most of them share one verb, the brace: get in its way, and hammer to hold it.

use super::body::*;
use super::directive::*;
use super::game::*;
use super::mat::*;
use super::people::*;
use super::player::*;
use super::rival::*;
use super::vehicles::*;
use super::world::*;
use super::Cue;
use crate::DT;
use macroquad::math::{vec2, Vec2};

/// Everything a stage goal can count.
pub const TALLIES: [&str; 37] = [
    // What only one map has.
    "span", "rotor", "cavein", "riots",
    "vans", "relic", "case", "away", "marked",
    "train", "plane", "wheel", "bell", "slab", "mast", "substation", "walker", "balloon", "ship", "wave", "barrage", "outrun", "escaped", "race", "duel", "orbit", "crushed", "beamed", "unseen",
    "viewers", "burst", "tanks", "coaches", "aircraft", "half", "wrecked", "revealed",
];

/// Everything a stage can start.
pub const ACTIONS: [&str; 33] = [
    "convoy", "heist", "marked",
    "train", "plane", "wheel", "bell", "slab", "masts", "substations", "walker", "balloon", "ship", "wave", "barrage", "fireball", "doom", "race", "drag", "orbit", "beam", "rival", "raid", "hunters", "riot", "tanks",
    "coaches", "heli", "jets", "warden", "crowd", "faithful", "stars",
];

/// Goals only a set piece can meet, and the actions that bring one.
const BIG_GOALS: [&str; 18] = ["relic", "race", "train", "plane", "wheel", "bell", "slab", "mast", "substation", "walker", "balloon", "ship", "wave", "barrage", "outrun", "escaped", "wrecked", "beamed"];
const BIG_ACTIONS: [&str; 18] = ["train", "plane", "wheel", "bell", "slab", "masts", "substations", "walker", "balloon", "ship", "wave", "barrage", "fireball", "doom", "race", "drag", "orbit", "beam"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BigK {
    /// A tram, a freight train or the royal train, down the middle of the street.
    Train,
    /// An airliner coming down. Catch it and it goes where you say.
    Plane,
    /// The big wheel: break its axle and it rolls.
    Wheel,
    /// The church bell, off its frame.
    Bell,
    /// Something heavy, falling: catch it, carry it, throw it.
    Slab,
    /// A transmitter mast.
    Mast,
    Substation,
    /// The ship's harvest beam, walking the street.
    Tractor,
    /// The sea, stood up.
    Wave,
    /// The gasworks going up, and coming after you.
    Fireball,
    /// Bombs in a line down the street.
    Barrage,
    /// GOLIATH (0), or St Ragnar in stone (1).
    Walker,
    /// The parade's inflatable.
    Balloon,
    /// A ship up on the land.
    Ship,
    /// Charges in a tower, counting down.
    Doom,
    /// Blitz, in a race.
    Racer,
    /// The news drone.
    Drone,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BPhase {
    /// Standing there until you do something to it.
    Wait,
    Live,
    /// You've got hold of it.
    Brace,
    Carried,
    /// Loose: rolling, tumbling, flying off.
    Loose,
    /// The walker on its face: its core is open.
    Down,
    Wreck,
    Gone,
}

/// A loose section: a carriage, a wing, a gondola.
#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub pos: Vec2,
    pub vel: Vec2,
    pub ang: f32,
    pub av: f32,
    pub w: f32,
    pub h: f32,
    pub look: u8,
    pub still: f32,
}

#[derive(Clone, Debug)]
pub struct Big {
    pub id: u32,
    pub kind: BigK,
    /// Which livery, or which kind of slab.
    pub variant: u8,
    pub phase: BPhase,
    /// Its nose at street level (trains, ships, waves), its middle (planes, wheels, walkers), or
    /// its foot (masts).
    pub pos: Vec2,
    pub vel: Vec2,
    pub dir: f32,
    pub ang: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub t: f32,
    /// How well you're holding it (0-1).
    pub k: f32,
    pub parts: Vec<Part>,
    pub hit: f32,
    pub cool: f32,
    /// Where it's meant to end up.
    pub goal_x: f32,
    /// The walker's feet and what's left of its knees, and the foot it's moving: (which, time,
    /// from, to, a stomp?).
    pub feet: [Vec2; 2],
    pub knees: [f32; 2],
    pub step: Option<(usize, f32, Vec2, Vec2, bool)>,
    pub rage: u8,
    /// A plane being held up by a supe (index into `rivals`).
    pub holder: Option<usize>,
    /// You caused this: what it kills is yours.
    pub yours: bool,
    /// A service train on the Underground (`maps/metro.rs`), not one a stage sent.
    pub tube: bool,
}

/// A cut to something arriving: the camera goes to it, its name comes up, the camera comes back.
#[derive(Clone, Debug)]
pub struct Cut {
    pub t: f32,
    pub dur: f32,
    pub focus: Focus,
    pub title: String,
    pub sub: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Focus {
    Big(u32),
    Rival(usize),
    At(Vec2),
}

/// On air: how many are watching, in millions.
#[derive(Clone, Copy, Debug, Default)]
pub struct Live {
    pub viewers: f32,
    pub peak: f32,
    last_total: f32,
    /// Seconds since anything worth watching.
    pub dull: f32,
    /// Seconds until a new camera, after you break one.
    pub lost: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DuelK {
    /// Dragged through the town at head height.
    Drag,
    /// Up out of the air, and back down.
    Orbit,
}

/// A fight that's left the street.
#[derive(Clone, Copy, Debug)]
pub struct Duel {
    pub kind: DuelK,
    pub ri: usize,
    pub t: f32,
    pub k: f32,
    pub dir: f32,
    /// You have the upper hand (you're the one doing the dragging).
    pub lead: bool,
    pub lead_t: f32,
    pub hits: u32,
    /// Seconds since the last blow (for the drawing).
    pub blow: f32,
}

/// Blows it takes to win the fight in orbit.
pub const ORBIT_HITS: u32 = 16;
/// When the climb ends, the fight ends, and you hit the ground.
pub const ORBIT_UP: f32 = 1.6;
pub const ORBIT_FALL: f32 = 6.4;
pub const ORBIT_LAND: f32 = 8.4;

pub const CAR_W: f32 = 104.0;
pub const CAR_H: f32 = 42.0;
pub const WHEEL_R: f32 = 86.0;
pub const PLANE_L: f32 = 230.0;
pub const SHIP_L: f32 = 430.0;
pub const WAVE_H: f32 = 92.0;
pub const WALKER_UP: f32 = 146.0;

/// A knee between a hip and a foot, bent out to `side`.
pub fn knee(hip: Vec2, foot: Vec2, side: f32) -> Vec2 {
    let (l1, l2) = (72.0f32, 80.0f32);
    let d = foot - hip;
    let dist = d.length().clamp(10.0, l1 + l2 - 1.0);
    let a = ((l1 * l1 + dist * dist - l2 * l2) / (2.0 * l1 * dist)).clamp(-1.0, 1.0).acos();
    let base = d.y.atan2(d.x);
    hip + Vec2::from_angle(base - a * side) * l1
}

impl Big {
    fn new(id: u32, kind: BigK, pos: Vec2, dir: f32) -> Big {
        Big {
            id,
            kind,
            variant: 0,
            phase: BPhase::Live,
            pos,
            vel: Vec2::ZERO,
            dir,
            ang: 0.0,
            hp: 100.0,
            max_hp: 100.0,
            t: 0.0,
            k: 0.0,
            parts: Vec::new(),
            hit: 0.0,
            cool: 0.0,
            goal_x: 0.0,
            feet: [pos; 2],
            knees: [0.0; 2],
            step: None,
            rage: 0,
            holder: None,
            yours: false,
            tube: false,
        }
    }

    /// Still something to deal with?
    pub fn alive(&self) -> bool {
        !matches!(self.phase, BPhase::Wreck | BPhase::Gone)
    }

    /// Where to look at it.
    pub fn focus(&self) -> Vec2 {
        match self.kind {
            BigK::Train | BigK::Ship => self.pos - vec2(self.dir * 60.0, 40.0),
            BigK::Mast | BigK::Substation => self.pos - vec2(0.0, 40.0),
            BigK::Wave | BigK::Fireball => self.pos - vec2(0.0, 50.0),
            _ => self.pos,
        }
    }

    pub fn hips(&self) -> [Vec2; 2] {
        [self.pos + vec2(-22.0, 18.0), self.pos + vec2(22.0, 18.0)]
    }

    /// Does a blow at `at` (radius `r`) land on it?
    fn struck(&self, at: Vec2, r: f32) -> bool {
        match self.kind {
            BigK::Train => {
                let along = (self.pos.x - at.x) * self.dir;
                self.phase == BPhase::Live && along > -8.0 - r && along < CAR_W * 5.0 + r && at.y > self.pos.y - CAR_H - r
            }
            BigK::Plane => (at - self.pos).length() < 40.0 + r || ((at.x - self.pos.x).abs() < PLANE_L * 0.5 && (at.y - self.pos.y).abs() < 14.0 + r),
            BigK::Wheel => (at - self.pos).length() < WHEEL_R + r * 0.5,
            BigK::Bell => (at - self.pos).length() < 18.0 + r,
            BigK::Mast => (at.x - self.pos.x).abs() < 10.0 + r && at.y > self.pos.y - 130.0 - r,
            BigK::Substation => (at.x - self.pos.x).abs() < 24.0 + r * 0.6 && at.y > self.pos.y - 44.0 - r,
            BigK::Balloon => (at.x - self.pos.x).abs() < 34.0 + r && (at.y - self.pos.y).abs() < 56.0 + r,
            BigK::Drone => (at - self.pos).length() < 10.0 + r,
            BigK::Walker => (at - self.pos).length() < 40.0 + r,
            _ => false,
        }
    }
}

impl Game {
    // ------------------------------------------------------------ counting

    pub fn tally(&self, what: &str) -> f32 {
        if what == "revealed" {
            return !self.player.disguised as u8 as f32;
        }
        self.tallies.get(what).copied().unwrap_or(0.0)
    }

    pub fn count(&mut self, what: &'static str, n: f32) {
        *self.tallies.entry(what).or_insert(0.0) += n;
    }

    /// Has the set-piece camera, a brace or a duel got hold of you?
    pub fn staged(&self) -> bool {
        self.cut.is_some() || self.duel.is_some()
    }

    fn big(&mut self, kind: BigK, pos: Vec2, dir: f32) -> usize {
        self.big_id += 1;
        self.bigs.push(Big::new(self.big_id, kind, pos, dir));
        self.bigs.len() - 1
    }

    pub fn start_cut(&mut self, focus: Focus, title: &str, sub: &str, dur: f32) {
        self.cut = Some(Cut { t: 0.0, dur, focus, title: title.into(), sub: sub.into() });
        self.player.iframes = self.player.iframes.max(dur + 0.6);
    }

    /// A heavy thing coming down: a ring, dust, the ground shaking with distance.
    pub fn thud(&mut self, at: Vec2, k: f32) {
        let d = (self.cam - at).length();
        self.shake((k - d / 1100.0).max(0.04));
        self.fx.push(Fx::Ring { at, r: 6.0, max: 60.0 + 110.0 * k, t: 0.35, col: 0xd8d0c0 });
        self.cues.push(if k > 0.6 { Cue::Rumble(at, k) } else { Cue::Slam(at) });
        for _ in 0..(20.0 * k) as usize {
            let s = self.rng.sym();
            self.world.parts_push(Particle { x: at.x, y: at.y - 2.0, vx: s * 320.0 * k, vy: -self.rng.range(20.0, 140.0), col: 0x9a948a, kind: PK::Dust, mat: AIR, life: 0.7 + self.rng.f(), size: 2 });
        }
    }

    /// Everyone inside a box is under something. Returns how many it killed.
    fn mangle(&mut self, a: Vec2, b: Vec2, imp: Vec2, dmg: f32, by: bool) -> u32 {
        let mut cues = std::mem::take(&mut self.cues);
        self.people.method = How::Crush;
        let mut n = 0;
        for i in 0..self.people.list.len() {
            let p = &self.people.list[i];
            if p.gone || p.held {
                continue;
            }
            let c = if p.ragdoll { p.body.p[CHEST] } else { p.chest() };
            if c.x < a.x || c.x > b.x || c.y < a.y || c.y > b.y || (!p.alive && p.ragdoll && self.tick % 5 != 0) {
                continue;
            }
            if self.people.hurt(i, c, imp, dmg, &mut self.world, &mut cues, by).0 {
                n += 1;
            }
        }
        self.cues = cues;
        if n > 0 && by {
            self.count("crushed", n as f32);
        }
        n
    }

    /// Clear cells in the way, if there are any.
    fn plough(&mut self, at: Vec2, r: f32, power: f32, push: Vec2) -> u32 {
        let mut any = false;
        for d in [vec2(0.0, 0.0), vec2(r * 0.6, 0.0), vec2(-r * 0.6, 0.0), vec2(0.0, r * 0.6), vec2(0.0, -r * 0.6)] {
            let (x, y) = ((at.x + d.x) as i32, (at.y + d.y) as i32);
            if y < self.world.ground_y && self.world.body_blocked(x, y) {
                any = true;
                break;
            }
        }
        if !any {
            return 0;
        }
        let n = self.world.blast(at.x, at.y, r, power, push);
        self.broken_recent += n as f32 * 0.2;
        n
    }

    /// Cars in a box are flung.
    fn shunt(&mut self, a: Vec2, b: Vec2, imp: Vec2, dmg: f32, by: bool) {
        let mut hits = Vec::new();
        for v in self.vehicles.list.iter_mut() {
            if v.gone || v.state == VState::Held || v.kind.flies() && !v.exploded {
                continue;
            }
            let c = v.center();
            if c.x + v.w * 0.4 > a.x && c.x - v.w * 0.4 < b.x && c.y > a.y && c.y < b.y && (v.vel - imp).length() > 120.0 {
                v.hurt(dmg, imp, by);
                hits.push(c);
            }
        }
        for c in hits {
            self.cues.push(Cue::CarHit(c));
        }
    }

    /// A set piece runs into a supe.
    fn hit_rivals(&mut self, a: Vec2, b: Vec2, dmg: f32, imp: Vec2) -> bool {
        let mut at = None;
        for r in self.rivals.iter_mut() {
            let c = r.chest();
            if r.fighting() && r.dormant.is_none() && !matches!(r.state, RState::Arrive { .. }) && c.x > a.x && c.x < b.x && c.y > a.y && c.y < b.y {
                // Nothing shrugs this off.
                let hp = r.hp - dmg;
                r.stagger = r.stagger.max(3.0);
                r.hp = hp.max(1.0);
                r.state = RState::Knocked { t: 1.1 };
                r.m.vel = imp;
                r.hit_flash = 0.2;
                if hp <= 0.0 {
                    r.hurt(50.0, imp);
                }
                at = Some(c);
            }
        }
        if let Some(c) = at {
            self.count("wrecked", 1.0);
            self.shrug_off = true;
            self.impact(c, 0.08);
            self.shake(0.9);
            self.cues.push(Cue::SuperHit(c));
            self.world.spray_blood(c, imp.normalize_or_zero(), 40, 300.0);
            self.bonus_text(c - vec2(0.0, 26.0), "THAT, HE FELT", 0xffd060);
        }
        at.is_some()
    }

    fn mash(&mut self, inp: &Input) -> bool {
        let held = self.player.qte_hold && (inp.punch_h || inp.jump_h) && self.tick % 7 == 0;
        let m = inp.punch_p || inp.jump_p || inp.use_p || held;
        if m {
            self.cues.push(Cue::QteBeep);
            self.shake(0.05);
        }
        m
    }

    fn let_go(&mut self) {
        if self.player.state == PState::Clash {
            self.player.state = PState::Free;
        }
    }

    // ------------------------------------------------------------ starting things

    /// A place a goal or an action names.
    pub fn place(&self, to: &str) -> Vec2 {
        let g = self.ground();
        if let Some(f) = to.strip_prefix("x:").and_then(|f| f.parse::<f32>().ok()) {
            return vec2(self.road.0 + (self.road.1 - self.road.0) * f, g);
        }
        match to {
            "end" => vec2(self.road.1 - 160.0, g),
            "start" => vec2(200.0, g),
            // The foot of the tallest building there is.
            "house" => match self.tallest(None) {
                Some(b) => vec2((self.world.buildings[b].x0 + self.world.buildings[b].x1) as f32 * 0.5, g),
                None => vec2(self.road.1 * 0.5, g),
            },
            "roof" => match self.tallest(None) {
                Some(b) => {
                    let b = &self.world.buildings[b];
                    vec2((b.x0 + b.x1) as f32 * 0.5, b.top as f32)
                }
                None => vec2(self.road.1 * 0.5, g),
            },
            _ => {
                let x = self.landmarks.iter().find(|(_, n)| n.starts_with(to)).map(|l| l.0).unwrap_or(self.road.1 * 0.5);
                vec2(x, g)
            }
        }
    }

    /// The tallest building still up (nearest `x` first, if given, within 900).
    fn tallest(&self, near: Option<f32>) -> Option<usize> {
        self.world
            .buildings
            .iter()
            .enumerate()
            .filter(|(_, b)| !b.toppled && near.map(|x| ((b.x0 + b.x1) as f32 * 0.5 - x).abs() < 900.0).unwrap_or(true))
            .max_by_key(|(_, b)| (b.ground - b.top) * if near.is_some() { 1 } else { 4 } + b.storeys as i32)
            .map(|(i, _)| i)
    }

    /// The side of you with more street on it.
    fn open_side(&self) -> f32 {
        if self.player.m.pos.x < (self.road.0 + self.road.1) * 0.5 { 1.0 } else { -1.0 }
    }

    /// Start one of `ACTIONS` ("name" or "name:arg"). Returns what to look at.
    pub fn stage_action(&mut self, act: &str) -> Option<Focus> {
        let (name, arg) = act.split_once(':').unwrap_or((act, ""));
        let n = arg.parse::<f32>().unwrap_or(0.0);
        let you = self.player.m.pos;
        let g = self.ground();
        let side = self.open_side();
        let id = |s: &Game| Some(Focus::Big(s.big_id));
        match name {
            "train" => {
                // In from the open side, so there's street to see it coming down.
                let i = self.big(BigK::Train, vec2(you.x + side * 1150.0, g), -side);
                let b = &mut self.bigs[i];
                let (variant, speed, hp) = match arg {
                    "freight" => (1, 330.0, 700.0),
                    "royal" => (2, 420.0, 900.0),
                    _ => (0, 460.0, 520.0),
                };
                b.variant = variant;
                b.max_hp = hp;
                b.hp = hp;
                b.goal_x = speed;
                b.vel.x = b.dir * speed;
                if variant == 1 {
                    // The freight's already leaving: it comes past you from behind.
                    b.pos.x = you.x - side * 420.0;
                    b.dir = side;
                    b.vel.x = side * speed;
                }
                self.cues.push(Cue::Horn(you));
                id(self)
            }
            "plane" => {
                let target = match arg {
                    "held" => you.x + side * 170.0,
                    "" => self.place("roof").x,
                    to => self.place(to).x,
                };
                let dir = if arg == "held" { -side } else { (target - you.x).signum() };
                let i = self.big(BigK::Plane, vec2(you.x - dir * 620.0, 70.0), dir);
                let b = &mut self.bigs[i];
                b.goal_x = target;
                b.vel = vec2(dir * 210.0, 22.0);
                if self.district.off_world() {
                    b.variant = 2;
                    b.vel = vec2(dir * 150.0, 14.0);
                } else if arg == "held" {
                    b.variant = 0;
                    b.pos = vec2(you.x + side * 170.0, 90.0);
                    b.vel = Vec2::ZERO;
                    b.phase = BPhase::Wait;
                    b.max_hp = 420.0;
                    b.hp = 420.0;
                    b.holder = self.rivals.iter().position(|r| r.fighting() && r.dormant.is_none());
                } else if self.dir.as_ref().map(|d| d.def.act >= 2).unwrap_or(false) {
                    b.variant = 1;
                }
                self.cues.push(Cue::Jet(you));
                id(self)
            }
            "wheel" => {
                // On the open street nearest the pier, or bowling straight at you.
                let i = if arg == "loose" {
                    let i = self.big(BigK::Wheel, vec2(you.x + side * 620.0, g - WHEEL_R), -side);
                    let b = &mut self.bigs[i];
                    b.phase = BPhase::Loose;
                    b.vel.x = -side * 380.0;
                    b.hp = 0.0;
                    i
                } else {
                    let x = (you.x + side * 380.0).clamp(self.road.0 + 200.0, self.road.1 - 120.0);
                    let i = self.big(BigK::Wheel, vec2(x, g - WHEEL_R - 8.0), side);
                    self.bigs[i].phase = BPhase::Wait;
                    self.bigs[i].hp = 300.0;
                    self.bigs[i].max_hp = 300.0;
                    i
                };
                for k in 0..10 {
                    self.bigs[i].parts.push(Part { pos: Vec2::ZERO, vel: Vec2::ZERO, ang: k as f32 * 0.6283, av: 0.0, w: 15.0, h: 15.0, look: 20, still: 0.0 });
                }
                id(self)
            }
            "bell" => {
                let x = self.landmarks.iter().find(|(_, n)| n.starts_with("St Ragnar") || n.starts_with("The Jubilee")).map(|l| l.0).unwrap_or(you.x + side * 260.0);
                let i = self.big(BigK::Bell, vec2(x, g - 210.0), -(x - you.x).signum());
                self.bigs[i].phase = BPhase::Wait;
                self.bigs[i].hp = 60.0;
                self.bigs[i].max_hp = 60.0;
                self.cues.push(Cue::Bell(vec2(x, g)));
                id(self)
            }
            "slab" => {
                let i = self.big(BigK::Slab, vec2(you.x + side * 60.0, 10.0), side);
                self.bigs[i].variant = match arg {
                    "container" => 1,
                    "module" => 2,
                    _ => 0,
                };
                id(self)
            }
            "masts" | "substations" => {
                let kind = if name == "masts" { BigK::Mast } else { BigK::Substation };
                let n = if n > 0.0 { n as usize } else { 3 };
                for k in 0..n {
                    // Either side of you, wherever there's a clear yard of pavement.
                    let s = if k % 2 == 0 { side } else { -side };
                    let mut x = you.x + s * (230.0 + 270.0 * (k / 2) as f32);
                    if x < self.road.0 + 80.0 || x > self.road.1 - 80.0 {
                        x = you.x + side * (230.0 + 270.0 * k as f32);
                    }
                    x = x.clamp(self.road.0 + 60.0, self.road.1 - 60.0);
                    let clear = |g0: &Game, x: f32| (-14..=14).step_by(7).all(|d| !g0.world.walk_blocked(x as i32 + d, g as i32 - 14) && g0.world.walk_blocked(x as i32 + d, g as i32 + 1));
                    for d in 0..60 {
                        let o = (d / 2) as f32 * 8.0 * if d % 2 == 0 { 1.0 } else { -1.0 };
                        if clear(self, x + o) {
                            x += o;
                            break;
                        }
                    }
                    let i = self.big(kind, vec2(x, g), 1.0);
                    self.bigs[i].phase = BPhase::Wait;
                    self.bigs[i].hp = 130.0;
                    self.bigs[i].max_hp = 130.0;
                    self.bigs[i].t = k as f32;
                }
                id(self)
            }
            "walker" => {
                let x = (you.x + side * 420.0).clamp(self.road.0 + 120.0, self.road.1 - 120.0);
                let i = self.big(BigK::Walker, vec2(x, g - WALKER_UP), -side);
                let b = &mut self.bigs[i];
                b.variant = if arg == "saint" { 1 } else { 0 };
                b.feet = [vec2(x - 30.0, g), vec2(x + 30.0, g)];
                b.knees = [320.0; 2];
                b.max_hp = if b.variant == 1 { 900.0 } else { 1300.0 };
                b.hp = b.max_hp;
                b.cool = 3.0;
                self.thud(vec2(x, g), 0.9);
                id(self)
            }
            "balloon" => {
                let i = self.big(BigK::Balloon, vec2(you.x + side * 260.0, g - 190.0), side);
                self.bigs[i].hp = 70.0;
                self.bigs[i].max_hp = 70.0;
                id(self)
            }
            "ship" => {
                // Comes up off the water at the end of the road. "ferry" is leaving instead.
                let shore = self.road.1;
                let i = self.big(BigK::Ship, vec2(shore + 150.0, g), -1.0);
                let b = &mut self.bigs[i];
                if arg == "ferry" {
                    b.variant = 1;
                    b.phase = BPhase::Wait;
                    b.pos = vec2(shore + 40.0, g);
                    b.dir = 1.0;
                    b.vel.x = 14.0;
                } else {
                    b.vel.x = -170.0;
                    b.goal_x = shore - 1500.0;
                }
                self.cues.push(Cue::Horn(vec2(shore, g)));
                id(self)
            }
            "wave" => {
                let i = self.big(BigK::Wave, vec2(you.x + 760.0, g), -1.0);
                self.bigs[i].vel.x = -300.0;
                self.bigs[i].max_hp = if n > 0.0 { n } else { 1.0 };
                self.cues.push(Cue::Water(vec2(you.x, g)));
                id(self)
            }
            "barrage" => {
                let i = self.big(BigK::Barrage, vec2(you.x - side * 420.0, g), side);
                self.bigs[i].max_hp = if n > 0.0 { n } else { 24.0 };
                self.cues.push(Cue::Jet(you));
                id(self)
            }
            "fireball" => {
                let from = self.landmarks.iter().find(|(_, n)| n.contains("Gasholder")).map(|l| l.0).unwrap_or(you.x);
                let dir = if (self.road.1 - you.x) > 1900.0 { 1.0 } else { -1.0 };
                // From behind you, whatever started it.
                let x = if (you.x - from) * dir > 260.0 && (you.x - from) * dir < 700.0 { from } else { you.x - dir * 420.0 };
                let x = x.clamp(self.road.0 + 10.0, self.road.1 - 10.0);
                let i = self.big(BigK::Fireball, vec2(x, g), dir);
                self.bigs[i].vel.x = dir * 250.0;
                self.bigs[i].goal_x = x + dir * 1900.0;
                self.explode(vec2(x, g - 40.0), 44.0, 360.0, true);
                self.explode(vec2(x - dir * 60.0, g - 90.0), 40.0, 340.0, true);
                self.flash = 0.8;
                id(self)
            }
            "doom" => {
                let bi = self.tallest(Some(you.x)).or_else(|| self.tallest(None))?;
                let b = &self.world.buildings[bi];
                let at = vec2((b.x0 + b.x1) as f32 * 0.5, b.top as f32);
                let i = self.big(BigK::Doom, at, 1.0);
                self.bigs[i].variant = bi.min(255) as u8;
                self.bigs[i].max_hp = if n > 0.0 { n } else { 15.0 };
                self.cues.push(Cue::Rumble(at, 0.8));
                id(self)
            }
            "race" => {
                let i = self.big(BigK::Racer, vec2(you.x + side * 30.0, g), side);
                let far = (if side > 0.0 { self.road.1 - 200.0 } else { self.road.0 + 200.0 } - you.x).abs();
                self.bigs[i].goal_x = you.x + side * far.min(if n > 0.0 { n } else { 2600.0 });
                self.bigs[i].cool = 1.0;
                id(self)
            }
            "drag" | "orbit" => {
                let ri = self.rivals.iter().position(|r| r.fighting() && r.dormant.is_none())?;
                self.player.drop_held();
                self.qte = None;
                let dir = side;
                self.duel = Some(Duel { kind: if name == "drag" { DuelK::Drag } else { DuelK::Orbit }, ri, t: 0.0, k: 0.45, dir, lead: false, lead_t: 0.0, hits: 0, blow: 1.0 });
                self.cues.push(Cue::PunchHeavy(self.player.chest()));
                self.impact(self.player.chest(), 0.07);
                Some(Focus::Rival(ri))
            }
            "beam" => {
                let i = self.big(BigK::Tractor, vec2(you.x + side * 160.0, g), side);
                self.bigs[i].goal_x = you.x;
                id(self)
            }
            "rival" => {
                let k = self.dir.as_ref().and_then(|d| d.def.rival.clone()).as_deref().and_then(RKind::from_str)?;
                if let Some(i) = self.rivals.iter().position(|r| r.kind == k && (r.fighting() || r.state == RState::Broken)) {
                    return Some(Focus::Rival(i));
                }
                self.spawn_rival(k);
                if let Some(d) = &mut self.dir {
                    d.rival_spawned = true;
                }
                self.shrug_off = false;
                Some(Focus::Rival(self.rivals.len() - 1))
            }
            "warden" => {
                for _ in 0..(n as usize).max(1) {
                    self.spawn_rival(RKind::Warden);
                    let i = self.rivals.len() - 1;
                    self.rivals[i].m.pos.x += self.rng.sym() * 120.0;
                }
                Some(Focus::Rival(self.rivals.len() - 1))
            }
            "raid" | "hunters" | "riot" => {
                let n = if n > 0.0 { n as usize } else { 6 };
                let mut at = you;
                for k in 0..n {
                    let (role, x) = match name {
                        "riot" => (Role::Police, you.x + side * (250.0 + 11.0 * k as f32)),
                        "hunters" => (if k % 2 == 0 { Role::Netter } else { Role::Sonic }, you.x + if k % 2 == 0 { side } else { -side } * (300.0 + 14.0 * k as f32)),
                        _ => (if k % 4 == 3 { Role::Soldier } else { Role::Armed }, you.x + if k % 2 == 0 { side } else { -side } * (300.0 + 14.0 * k as f32)),
                    };
                    let x = x.clamp(self.road.0 + 30.0, self.road.1 - 30.0);
                    let i = self.people.spawn(role, x, g);
                    let p = &mut self.people.list[i];
                    p.act = Act::Pursue;
                    p.xmin = 0.0;
                    p.xmax = self.world.w as f32;
                    p.facing = (you.x - x).signum();
                    p.ammo = if role.is_hunter() { 99 } else { 24 };
                    at = vec2(x, g);
                }
                if name == "riot" && !self.district.off_world() {
                    for k in 0..2 {
                        let x = (you.x + side * (270.0 + 11.0 * n as f32 + 70.0 * k as f32)).clamp(self.road.0 + 60.0, self.road.1 - 60.0);
                        let i = self.vehicles.spawn(VKind::Armed, x, g, -side);
                        let v = &mut self.vehicles.list[i];
                        v.state = VState::Stop;
                        v.cruise = 0.0;
                        v.vel = Vec2::ZERO;
                        v.unloaded = true;
                    }
                }
                self.heat.seen(self.player.chest());
                Some(Focus::At(at))
            }
            "tanks" => {
                let n = if n > 0.0 { n as usize } else { 2 };
                for k in 0..n {
                    let x = (you.x + side * (520.0 + 130.0 * k as f32)).clamp(self.road.0 + 60.0, self.road.1 - 60.0);
                    let i = self.vehicles.spawn(VKind::Tank, x, g, -side);
                    self.vehicles.list[i].cool = 2.0 + k as f32;
                }
                Some(Focus::At(vec2((you.x + side * 520.0).clamp(self.road.0 + 60.0, self.road.1 - 60.0), g)))
            }
            "convoy" => {
                // DECON's vans, coming through from behind you.
                let n = if n > 0.0 { n as usize } else { 3 };
                for k in 0..n {
                    let x = (you.x - side * (520.0 + 120.0 * k as f32)).clamp(self.road.0 + 30.0, self.road.1 - 30.0);
                    self.vehicles.spawn(VKind::Decon, x, g, side);
                }
                Some(Focus::At(vec2((you.x - side * 520.0).max(self.road.0 + 60.0), g)))
            }
            "coaches" => {
                let n = if n > 0.0 { n as usize } else { 2 };
                for k in 0..n {
                    let x = (you.x + side * (260.0 + 150.0 * k as f32)).clamp(self.road.0 + 60.0, self.road.1 - 60.0);
                    let i = self.vehicles.spawn(VKind::Coach, x, g, side);
                    self.vehicles.list[i].vel.x = 0.0;
                }
                Some(Focus::At(vec2(you.x + side * 300.0, g)))
            }
            "heli" => {
                for k in 0..(n as usize).max(1) {
                    let i = self.vehicles.spawn(VKind::Heli, you.x + side * (420.0 + 120.0 * k as f32), 70.0 + 26.0 * k as f32, -side);
                    self.vehicles.list[i].state = VState::Drive;
                }
                self.heat.heli_t = 30.0;
                Some(Focus::At(vec2(you.x + side * 300.0, 120.0)))
            }
            "jets" => {
                for k in 0..(n as usize).max(1) {
                    let i = self.vehicles.spawn(VKind::Jet, you.x - side * (900.0 + 240.0 * k as f32), 80.0, side);
                    self.vehicles.list[i].state = VState::Drive;
                }
                None
            }
            "crowd" | "faithful" => {
                let n = if n > 0.0 { n as usize } else { 10 };
                let mut at = you;
                for k in 0..n {
                    let x = (you.x + side * (70.0 + 15.0 * k as f32)).clamp(self.road.0 + 30.0, self.road.1 - 30.0);
                    let role = if name == "faithful" { Role::Believer } else { Role::Civ };
                    let i = self.people.spawn(role, x, g);
                    let p = &mut self.people.list[i];
                    p.xmin = self.road.0 + 30.0;
                    p.xmax = self.road.1 - 30.0;
                    p.facing = (you.x - x).signum();
                    if role == Role::Believer {
                        p.act = Act::Kneel;
                        p.t = 40.0;
                    }
                    at = vec2(x, g);
                }
                Some(Focus::At(at))
            }
            // An operation's (`heist.rs`): "heist:31" is three wanted and one spare.
            "heist" => {
                let n = if n > 0.0 { n as u32 } else { 31 };
                self.start_heist(n / 10, n % 10);
                None
            }
            "marked" => {
                self.start_marks((n as u32).max(1));
                None
            }
            "stars" => {
                if self.heat.stars < n as u8 {
                    let c = self.player.chest();
                    self.heat.points = self.heat.points.max(super::heat::STARS[(n as usize).clamp(1, 5) - 1]);
                    self.heat.add(3.0, c);
                    self.heat.seen(c);
                }
                None
            }
            _ => None,
        }
    }

    // ------------------------------------------------------------ stages

    /// Begin stage `i`: its goals, its lines, its action, its camera cut.
    pub fn enter_stage(&mut self, i: usize) {
        let Some(mut d) = self.dir.take() else { return };
        let Some(s) = d.def.stages.get(i).cloned() else {
            self.dir = Some(d);
            return;
        };
        d.stage = i;
        d.stage_t = 0.0;
        d.idle_t = 0.0;
        d.next = None;
        d.def.goals = s.goals.clone();
        d.progress = vec![0.0; s.goals.len()];
        self.tallies.clear();
        self.kill_ts.clear();
        d.base = s.goals.iter().map(|g| self.goal_count(g)).collect();
        self.dir = Some(d);
        self.set_rules(&s.rules);
        let mut look = None;
        for a in s.enter.iter() {
            look = self.stage_action(a).or(look);
        }
        for (who, line) in s.say.iter() {
            self.say(who, line);
        }
        match (&s.reveal, look) {
            (Some((t, sub)), Some(f)) => {
                self.banner = None;
                self.start_cut(f, t, sub, 2.7);
            }
            (Some((t, sub)), None) => self.banner = Some((t.clone(), sub.clone(), 2.6)),
            (None, _) if i > 0 => self.banner = Some((s.title.clone(), s.goals.first().map(|g| g.label()).unwrap_or_default(), 2.2)),
            _ => {}
        }
    }

    fn set_rules(&mut self, rules: &[String]) {
        let has = |r: &str| rules.iter().any(|x| x == r);
        self.dark_to = if has("dark") { 1.0 } else { 0.0 };
        self.rule_fed = has("fed");
        self.rule_shrug = has("shrug");
        if has("live") {
            if self.live.is_none() {
                self.live = Some(Live { viewers: 0.4, last_total: self.style.total, ..Default::default() });
            }
        } else {
            self.live = None;
            self.bigs.retain(|b| b.kind != BigK::Drone);
        }
    }

    /// The raw reading behind a counted goal.
    pub fn goal_count(&self, g: &Goal) -> f32 {
        let s = &self.stats;
        match g {
            Goal::Harvest { .. } => s.harvested as f32,
            Goal::Kill { .. } => (s.civ_kills + s.force_kills) as f32,
            Goal::KillForces { .. } => s.force_kills as f32,
            Goal::Topple { .. } => s.toppled as f32,
            Goal::Convoy { .. } => s.convoy as f32,
            Goal::Cars { .. } => s.cars as f32,
            Goal::Hunters { .. } => s.hunters as f32,
            Goal::Wardens { .. } => s.wardens as f32,
            Goal::Spaced { .. } => s.spaced as f32,
            Goal::Do { what, .. } => self.tally(what),
            _ => 0.0,
        }
    }

    /// Run the stage's clock: the pause between stages, the time limit, and starting a set piece
    /// again if it's gone without being dealt with.
    pub fn step_stage(&mut self, d: &mut DirState, all: bool, dt: f32) -> Option<usize> {
        let n = d.def.stages.len();
        if n == 0 || d.done {
            return None;
        }
        if self.cut.is_none() {
            d.stage_t += dt;
        }
        if let Some(t) = &mut d.next {
            *t -= DT;
            return if *t <= 0.0 { Some(d.stage + 1) } else { None };
        }
        if all && d.stage + 1 < n {
            d.next = Some(1.3);
            self.cues.push(Cue::QteGood);
            // Clear up what the stage left running.
            for b in self.bigs.iter_mut().filter(|b| matches!(b.kind, BigK::Drone | BigK::Racer | BigK::Tractor | BigK::Mast)) {
                b.phase = BPhase::Gone;
            }
            return None;
        }
        if all {
            return None;
        }
        let s = &d.def.stages[d.stage];
        if let Some(l) = s.limit {
            if d.stage_t > l {
                if let Some((who, line)) = &s.late {
                    let (who, line) = (who.clone(), line.clone());
                    self.say(&who, &line);
                }
                self.banner = Some(("TOO SLOW".into(), "Again.".into(), 1.6));
                self.cues.push(Cue::QteBad);
                self.clear_bigs();
                return Some(d.stage);
            }
        }
        // Anything left that could finish it?
        let you = self.player.m.pos.x;
        let needs = d.def.goals.iter().enumerate().any(|(i, g)| d.progress[i] < g.target() - 0.001 && matches!(g, Goal::Do { .. } | Goal::Absorb { .. } | Goal::Defeat { .. } | Goal::Wardens { .. } | Goal::Hunters { .. } | Goal::KillForces { .. }));
        let something = self.bigs.iter().any(|b| b.alive() && !b.tube && b.kind != BigK::Drone)
            || self.duel.is_some()
            || self.relic.is_some()
            || self.live.is_some()
            || self.vehicles.list.iter().any(|v| !v.gone && !v.exploded && (matches!(v.kind, VKind::Tank | VKind::Coach | VKind::Heli) || v.kind == VKind::Decon && v.state == VState::Drive))
            || self.rivals.iter().any(|r| r.fighting() || r.state == RState::Broken)
            || self.people.list.iter().any(|p| p.standing() && p.role.is_force() && p.act != Act::Surrender && (p.x - you).abs() < 1100.0);
        // Or the goal wants a set piece and there isn't one, whoever else is still about.
        let wants = d.def.goals.iter().enumerate().any(|(i, g)| d.progress[i] < g.target() - 0.001 && matches!(g, Goal::Do { what, .. } if BIG_GOALS.contains(&what.as_str())));
        let big = self.duel.is_some() || self.relic.is_some() || self.bigs.iter().any(|b| b.alive() && !b.tube && b.kind != BigK::Drone);
        let bare = wants && !big && s.enter.iter().any(|a| BIG_ACTIONS.contains(&a.split(':').next().unwrap_or("")));
        d.idle_t = if needs && !something || bare { d.idle_t + dt } else { 0.0 };
        if d.idle_t > 6.0 {
            d.idle_t = 0.0;
            for a in s.enter.clone() {
                // Never a second riot on top of the first.
                if something && !BIG_ACTIONS.contains(&a.split(':').next().unwrap_or("")) {
                    continue;
                }
                if !matches!(a.as_str(), "stars") && !a.starts_with("crowd") && !a.starts_with("faithful") {
                    self.stage_action(&a);
                }
            }
        }
        None
    }

    /// Everything big goes, and you're let go of.
    pub fn clear_bigs(&mut self) {
        if self.bigs.iter().any(|b| b.phase == BPhase::Brace) {
            self.let_go();
        }
        self.bigs.clear();
    }

    /// Where the current goal is, for the arrow at the edge of the screen.
    pub fn marker(&self) -> Option<Vec2> {
        let d = self.dir.as_ref()?;
        if d.done || d.next.is_some() || d.def.stages.is_empty() {
            return None;
        }
        for (i, g) in d.def.goals.iter().enumerate() {
            if d.progress[i] >= g.target() - 0.001 {
                continue;
            }
            match g {
                Goal::Reach { to, .. } => return Some(self.place(to)),
                Goal::Do { what, .. } => {
                    if let Some(p) = self.ops_marker(what) {
                        return Some(p);
                    }
                    let you = self.player.chest();
                    if let Some(b) = self.bigs.iter().filter(|b| b.alive() && !matches!(b.kind, BigK::Drone | BigK::Doom)).min_by(|a, b| (a.pos - you).length().total_cmp(&(b.pos - you).length())) {
                        if b.kind == BigK::Plane && b.phase == BPhase::Brace {
                            return Some(vec2(b.goal_x, self.ground() - 60.0));
                        }
                        if b.kind == BigK::Racer {
                            return Some(vec2(b.goal_x, self.ground()));
                        }
                        return Some(b.focus());
                    }
                    let near = |a: &Vec2, b: &Vec2| (*a - you).length().total_cmp(&(*b - you).length());
                    let fixed = match what.as_str() {
                        "span" => self.land.spans.iter().filter(|s| !s.fell).map(|s| vec2(s.pier as f32, self.ground() - 24.0)).min_by(near),
                        "rotor" => self.land.rotors.iter().filter(|r| r.up).map(|r| r.hub).min_by(near),
                        "riots" => self.world.plan.boxes.iter().filter(|b| !b.broken && b.wing != 255).map(|b| b.at).min_by(near),
                        _ => None,
                    };
                    if fixed.is_some() {
                        return fixed;
                    }
                    let k = match what.as_str() {
                        "tanks" => VKind::Tank,
                        "coaches" => VKind::Coach,
                        "aircraft" => VKind::Heli,
                        _ => continue,
                    };
                    if let Some(v) = self.vehicles.list.iter().filter(|v| v.kind == k && !v.gone && !v.exploded).min_by(|a, b| (a.pos - you).length().total_cmp(&(b.pos - you).length())) {
                        return Some(v.center());
                    }
                }
                Goal::Convoy { .. } => {
                    if let Some(v) = self.vehicles.list.iter().find(|v| v.kind == VKind::Decon && !v.gone && !v.exploded) {
                        return Some(v.center());
                    }
                    if let Some((p, _)) = self.relic {
                        return Some(p);
                    }
                }
                _ => {}
            }
        }
        None
    }

    /// The camera cut's clock. Any press after a moment skips it.
    pub fn step_cut(&mut self, inp: &Input) {
        let Some(c) = &mut self.cut else { return };
        c.t += DT;
        if c.t > 0.5 && c.t < c.dur - 0.4 && (inp.jump_p || inp.punch_p || inp.use_p) {
            c.t = c.dur - 0.4;
        }
        if c.t >= c.dur {
            self.cut = None;
        }
    }

    /// What the cut is looking at now, and how far over to it the camera is (0-1).
    pub fn cut_view(&self) -> Option<(Vec2, f32)> {
        let c = self.cut.as_ref()?;
        let at = match c.focus {
            Focus::Big(id) => self.bigs.iter().find(|b| b.id == id).map(|b| b.focus()).unwrap_or(self.player.m.pos - vec2(0.0, 60.0)),
            Focus::Rival(i) => self.rivals.get(i).map(|r| r.chest()).unwrap_or(self.player.m.pos),
            Focus::At(p) => p - vec2(0.0, 40.0),
        };
        let k = (c.t / 0.45).min(1.0) * ((c.dur - c.t) / 0.4).clamp(0.0, 1.0);
        Some((at, k * k * (3.0 - 2.0 * k)))
    }

    // ------------------------------------------------------------ hitting them

    /// A blow, blast, beam or thrown car lands on whatever's big and near.
    pub fn strike_bigs(&mut self, at: Vec2, r: f32, dmg: f32, dir: Vec2, imp: f32) -> bool {
        self.strike_big(at, r, dmg, dir, imp, false)
    }

    /// `blast`: an explosion, not a blow. A train running through a street of parked cars sets
    /// plenty off, and mustn't be stopped by them.
    pub(crate) fn strike_big(&mut self, at: Vec2, r: f32, dmg: f32, dir: Vec2, imp: f32, blast: bool) -> bool {
        let mut any = false;
        for i in 0..self.bigs.len() {
            let b = &self.bigs[i];
            if !b.alive() || blast && matches!(b.kind, BigK::Train | BigK::Wheel | BigK::Bell) {
                continue;
            }
            // The walker's knees first.
            if b.kind == BigK::Walker && b.phase == BPhase::Live {
                let hips = b.hips();
                let mut leg = None;
                for l in 0..2 {
                    let kn = knee(hips[l], b.feet[l], if l == 0 { 1.0 } else { -1.0 });
                    let near = |a: Vec2, c: Vec2| {
                        let ab = c - a;
                        let t = ((at - a).dot(ab) / ab.length_squared().max(1.0)).clamp(0.0, 1.0);
                        (a + ab * t - at).length()
                    };
                    let d = near(kn, b.feet[l]).min(near(hips[l], kn));
                    if d < r + 12.0 && leg.map(|(_, e)| d < e).unwrap_or(true) {
                        leg = Some((l, d));
                    }
                }
                if let Some((l, _)) = leg {
                    let b = &mut self.bigs[i];
                    b.knees[l] -= dmg;
                    b.hit = 0.15;
                    any = true;
                    if b.knees[l] <= 0.0 {
                        b.phase = BPhase::Down;
                        b.step = None;
                        b.t = 0.0;
                        b.vel = vec2((l as f32 * 2.0 - 1.0) * 60.0, 0.0);
                        let at = b.pos;
                        self.impact(at, 0.08);
                        self.bonus_text(at, "KNEE GONE", 0xffd060);
                        self.cues.push(Cue::Creak(at));
                        self.cues.push(Cue::SuperHit(at));
                    }
                    continue;
                }
            }
            if !self.bigs[i].struck(at, r) {
                continue;
            }
            any = true;
            let b = &mut self.bigs[i];
            b.hit = 0.15;
            let (kind, phase) = (b.kind, b.phase);
            match kind {
                // One that's coming at you takes more than a punch: get in its way.
                BigK::Wheel if phase == BPhase::Loose && !b.yours => self.cues.push(Cue::CarHit(at)),
                BigK::Wheel if phase == BPhase::Loose => {
                    // Kick it on.
                    b.vel.x = (b.vel.x + dir.x.signum() * (90.0 + imp * 0.14)).clamp(-560.0, 560.0);
                    b.yours = true;
                    self.cues.push(Cue::CarHit(at));
                }
                BigK::Bell => {
                    let p = b.pos;
                    if phase == BPhase::Wait {
                        b.hp -= dmg;
                        if b.hp <= 0.0 {
                            b.phase = BPhase::Loose;
                            b.vel = vec2(dir.x * 120.0, -60.0);
                            b.yours = true;
                            self.count("bell", 1.0);
                        }
                    } else {
                        b.vel += vec2(dir.x.signum() * (160.0 + imp * 0.35), -imp * 0.12);
                        b.vel.x = b.vel.x.clamp(-820.0, 820.0);
                        b.yours = true;
                    }
                    self.cues.push(Cue::Bell(p));
                }
                BigK::Walker => {
                    let open = phase == BPhase::Down;
                    b.hp -= dmg * if open { 1.6 } else { 0.25 };
                    if !open && dmg > 8.0 && self.tick % 3 == 0 {
                        self.fx.push(Fx::Text { at: at - vec2(0.0, 8.0), s: "GO FOR THE KNEES".into(), t: 0.7, col: 0xa0a0a8 });
                    }
                    if self.bigs[i].hp <= 0.0 && self.bigs[i].phase != BPhase::Down {
                        let b = &mut self.bigs[i];
                        b.phase = BPhase::Down;
                        b.step = None;
                        b.t = 0.0;
                    }
                }
                BigK::Plane => {
                    b.hp -= dmg;
                }
                _ => {
                    b.hp -= dmg;
                    if b.hp <= 0.0 {
                        self.big_broken(i, dir);
                    }
                }
            }
        }
        any
    }

    fn big_broken(&mut self, i: usize, dir: Vec2) {
        let (kind, pos) = (self.bigs[i].kind, self.bigs[i].pos);
        match kind {
            BigK::Train => self.wreck_train(i, 1.0),
            BigK::Wheel => {
                let b = &mut self.bigs[i];
                b.phase = BPhase::Loose;
                b.yours = true;
                let s = if dir.x.abs() > 0.1 { dir.x.signum() } else { self.player.facing };
                b.vel.x = s * 130.0;
                self.count("wheel", 1.0);
                self.impact(pos, 0.08);
                self.thud(pos + vec2(0.0, WHEEL_R), 0.8);
                self.cues.push(Cue::Creak(pos));
                self.bonus_text(pos - vec2(0.0, 20.0), "OFF ITS AXLE", 0xffd060);
                self.news.push("PROMENADE WHEEL 'TEMPORARILY OUT OF SERVICE'".into());
            }
            BigK::Mast | BigK::Substation => {
                self.bigs[i].phase = BPhase::Wreck;
                self.bigs[i].t = 0.0;
                self.bigs[i].dir = if dir.x >= 0.0 { 1.0 } else { -1.0 };
                self.count(if kind == BigK::Mast { "mast" } else { "substation" }, 1.0);
                self.explode(pos - vec2(0.0, 20.0), 16.0, 120.0, true);
                self.cues.push(Cue::Lightning(pos));
                self.cues.push(Cue::PowerDown(pos));
                for _ in 0..40 {
                    let v = Vec2::from_angle(self.rng.f() * 6.28) * self.rng.range(60.0, 320.0);
                    self.world.parts_push(Particle { x: pos.x, y: pos.y - 24.0, vx: v.x, vy: v.y - 80.0, col: 0x90c8ff, kind: PK::Spark, mat: AIR, life: 0.4 + self.rng.f() * 0.6, size: 1 });
                }
                if kind == BigK::Substation {
                    // A third of the estate goes out with each.
                    self.dark_to = (self.dark_to + 0.34).min(1.0);
                    self.flash = 0.4;
                }
            }
            BigK::Balloon => {
                let b = &mut self.bigs[i];
                b.phase = BPhase::Loose;
                b.t = 0.0;
                b.vel = vec2(-dir.x.signum() * 160.0, -160.0);
                b.yours = true;
                self.count("balloon", 1.0);
                self.cues.push(Cue::GasLeak(pos));
                self.bonus_text(pos, "PFFFFFFT", 0xffa0c0);
            }
            BigK::Drone => {
                self.bigs[i].phase = BPhase::Gone;
                self.fx.push(Fx::Flash { at: pos, r: 14.0, t: 0.12 });
                self.cues.push(Cue::Smash(pos, 0.3));
                if let Some(l) = &mut self.live {
                    l.lost = 4.0;
                }
            }
            _ => {}
        }
    }

    // ------------------------------------------------------------ stepping

    pub fn step_sets(&mut self, inp: &Input, dt: f32) {
        self.prompt = None;
        self.dark += (self.dark_to - self.dark) * (dt * 1.8).min(1.0);
        // Blasts on a fuse (a crash running along its length).
        let mut k = 0;
        while k < self.booms.len() {
            self.booms[k].3 -= dt;
            if self.booms[k].3 <= 0.0 {
                let (at, r, p, _) = self.booms.swap_remove(k);
                self.explode(at, r, p, true);
            } else {
                k += 1;
            }
        }
        // Several at once: the best run of kills inside five seconds.
        let now = self.stats.time;
        self.kill_ts.retain(|t| now - *t < 5.0);
        let run = self.kill_ts.len() as f32;
        if run > self.tally("burst") {
            self.tallies.insert("burst", run);
        }
        self.step_supe_rules(dt);
        self.step_live(dt);
        self.step_duel(inp, dt);
        // Thrown cars, bodies and posts land on big things too.
        for vi in 0..self.vehicles.list.len() {
            let v = &self.vehicles.list[vi];
            if v.state == VState::Loose && v.vel.length() > 260.0 {
                let (c, vel) = (v.center(), v.vel);
                // Not one the thing itself has just knocked on ahead.
                if self.bigs.iter().any(|b| b.alive() && b.vel.x.abs() > 90.0 && b.vel.x * vel.x > 0.0 && (b.pos.x - c.x).abs() < 640.0) {
                    continue;
                }
                if self.strike_bigs(c, 16.0, vel.length() * 0.28, vel.normalize_or_zero(), vel.length()) {
                    let v = &mut self.vehicles.list[vi];
                    v.vel *= -0.25;
                    v.hp -= 90.0;
                    self.cues.push(Cue::CarHit(c));
                }
            }
        }
        for i in 0..self.bigs.len() {
            if self.bigs[i].phase == BPhase::Gone {
                continue;
            }
            self.bigs[i].t += dt;
            self.bigs[i].hit = (self.bigs[i].hit - dt).max(0.0);
            self.bigs[i].cool -= dt;
            if self.cinematic {
                // On a cutscene's stage it only stands there, breathing.
                self.bigs[i].t += dt;
                continue;
            }
            match self.bigs[i].kind {
                BigK::Train if self.bigs[i].tube => self.step_tube(i, inp, dt),
                BigK::Train => self.step_train(i, inp, dt),
                BigK::Plane => self.step_plane(i, inp, dt),
                BigK::Wheel => self.step_wheel(i, inp, dt),
                BigK::Bell => self.step_bell(i, dt),
                BigK::Slab => self.step_slab(i, inp, dt),
                BigK::Mast | BigK::Substation => {}
                BigK::Tractor => self.step_tractor(i, dt),
                BigK::Wave => self.step_tide(i, dt),
                BigK::Fireball => self.step_fireball(i, dt),
                BigK::Barrage => self.step_barrage(i, dt),
                BigK::Walker => self.step_walker(i, inp, dt),
                BigK::Balloon => self.step_balloon(i, dt),
                BigK::Ship => self.step_ship(i, inp, dt),
                BigK::Doom => self.step_doom(i, dt),
                BigK::Racer => self.step_racer(i, dt),
                BigK::Drone => self.step_drone(i, dt),
            }
        }
        if self.tick % 60 == 0 {
            let you = self.player.m.pos.x;
            self.bigs.retain(|b| b.phase != BPhase::Gone && !(b.phase == BPhase::Wreck && (b.pos.x - you).abs() > 2400.0));
        }
    }

    /// Supes who can't be beaten the plain way, and the halfway mark.
    fn step_supe_rules(&mut self, dt: f32) {
        let masts = self.bigs.iter().any(|b| b.kind == BigK::Mast && b.alive());
        let mut half = false;
        let mut note = None;
        // He isn't yours to finish until the stage says so.
        let early = self.dir.as_ref().map(|d| !d.def.stages.is_empty() && !d.done && !d.def.goals.iter().any(|g| matches!(g, Goal::Absorb { .. } | Goal::Defeat { .. }))).unwrap_or(false);
        for r in self.rivals.iter_mut().filter(|r| r.kind != RKind::Warden && r.dormant.is_none()) {
            if r.hp < r.max_hp * 0.5 {
                half = true;
            }
            if !r.fighting() {
                continue;
            }
            if self.rule_fed && masts && r.hp < r.max_hp * 0.8 {
                r.hp += r.max_hp * 0.5 * dt;
                note = Some((r.head(), if r.kind == RKind::Handler { "THE RACKS ARE FEEDING IT" } else { "THE MASTS ARE FEEDING HIM" }, 0x90c8ff));
            }
            if early && r.hp < r.max_hp * 0.2 {
                r.hp = r.max_hp * 0.2;
            }
            if self.rule_shrug && !self.shrug_off && r.hp < r.max_hp * 0.4 {
                r.hp = r.max_hp * 0.4;
                note = Some((r.head(), "USE SOMETHING BIGGER", 0xa0a0a8));
            }
        }
        if half {
            self.tallies.insert("half", 1.0);
        }
        if let Some((at, s, col)) = note {
            if self.tick % 90 == 0 {
                self.bonus_text(at - vec2(0.0, 16.0), s, col);
            }
        }
    }

    /// Carriages, wings and gondolas: heavy boxes that tumble, crush and smash through.
    fn step_parts(&mut self, i: usize, dt: f32) {
        let g = self.ground();
        let mut parts = std::mem::take(&mut self.bigs[i].parts);
        let by = self.bigs[i].yours;
        for p in parts.iter_mut() {
            if p.still > 1.2 {
                continue;
            }
            p.vel.y += 1100.0 * self.world.grav_k * dt;
            p.pos += p.vel * dt;
            p.ang += p.av * dt;
            let (s, c) = p.ang.sin_cos();
            let ext = (p.w * s).abs() * 0.5 + (p.h * c).abs() * 0.5;
            let wide = (p.w * c).abs() * 0.5 + (p.h * s).abs() * 0.5;
            let speed = p.vel.length();
            if p.pos.y + ext > g {
                p.pos.y = g - ext;
                if p.vel.y > 160.0 {
                    let k = (p.vel.y / 700.0).min(0.8);
                    self.thud(vec2(p.pos.x, g), k);
                    self.world.blast(p.pos.x, g + 1.0, 9.0, 130.0, vec2(0.0, -120.0));
                    self.cues.push(Cue::CarHit(p.pos));
                }
                p.vel.y *= -0.22;
                p.vel.x *= 1.0 - (dt * 2.4).min(0.5);
                p.av *= 1.0 - (dt * 4.0).min(0.6);
                // Settle onto a side.
                let q = std::f32::consts::FRAC_PI_2;
                let near = (p.ang / q).round() * q;
                p.av += (near - p.ang) * dt * 9.0;
            }
            if speed > 150.0 {
                let n = self.plough(p.pos + p.vel.normalize_or_zero() * wide * 0.7, (p.h * 0.55).max(10.0), 240.0, p.vel * 0.5);
                if n > 0 {
                    p.vel *= 0.93;
                    if self.tick % 6 == 0 {
                        self.cues.push(Cue::Smash(p.pos, 0.7));
                    }
                }
                self.mangle(p.pos - vec2(wide, ext), p.pos + vec2(wide, ext), p.vel * 0.9, speed * 0.35, by);
                self.shunt(p.pos - vec2(wide, ext + 6.0), p.pos + vec2(wide, ext), p.vel, 60.0, by);
            }
            p.still = if speed < 24.0 { p.still + dt } else { 0.0 };
        }
        self.bigs[i].parts = parts;
    }

    // ------------------------------------------------------------ the train

    /// A service train with its nose at `pos`. Returns its id.
    pub(crate) fn tube_train(&mut self, pos: Vec2, dir: f32, speed: f32) -> u32 {
        let i = self.big(BigK::Train, pos, dir);
        let b = &mut self.bigs[i];
        b.variant = 3;
        b.tube = true;
        b.max_hp = 520.0;
        b.hp = 520.0;
        b.goal_x = speed;
        b.vel.x = dir * speed;
        b.id
    }

    /// Standing on the roof of it, you go where it goes.
    pub(crate) fn ride_roof(&mut self, i: usize, dt: f32) {
        let (nose, dir) = (self.bigs[i].pos, self.bigs[i].dir);
        let you = self.player.m.pos;
        let along = (nose.x - you.x) * dir;
        let top = self.ground() - CAR_H;
        if along > 0.0 && along < CAR_W * 5.0 && you.y > top - 4.0 && you.y < top + 14.0 && self.player.m.vel.y >= -1.0 && self.player.state != PState::Clash {
            self.player.m.pos.y = top;
            self.player.m.pos.x += self.bigs[i].vel.x * dt;
            self.player.m.vel.y = 0.0;
            self.player.m.on_ground = true;
            self.player.coyote = COYOTE;
            self.prompt = Some(("TEAR IT UP: PUNCH, STOMP, OR GET IN FRONT".into(), -1.0));
        }
    }

    pub(crate) fn step_train(&mut self, i: usize, inp: &Input, dt: f32) {
        let g = self.ground();
        let (phase, dir, variant) = (self.bigs[i].phase, self.bigs[i].dir, self.bigs[i].variant);
        if phase == BPhase::Wreck {
            self.step_parts(i, dt);
            return;
        }
        let cruise = self.bigs[i].goal_x;
        let nose = self.bigs[i].pos;
        let you = self.player.m.pos;
        if phase == BPhase::Live {
            let v = self.bigs[i].vel.x;
            self.bigs[i].vel.x += (dir * cruise - v) * (dt * 1.5).min(1.0);
            self.bigs[i].pos.x += self.bigs[i].vel.x * dt;
            // In front of it?
            let gap = (you.x - nose.x) * dir;
            let front = gap > -20.0 && gap < 16.0 && you.y > g - 46.0 && self.player.alive();
            if front && self.cut.is_none() && !matches!(self.player.state, PState::Clash | PState::Knocked { .. }) && self.bigs[i].cool <= 0.0 && self.duel.is_none() {
                self.player.drop_held();
                self.reveal();
                self.player.flying = false;
                self.player.state = PState::Clash;
                let b = &mut self.bigs[i];
                b.phase = BPhase::Brace;
                b.k = 0.36;
                b.t = 0.0;
                self.impact(self.player.chest(), 0.07);
                self.shake(0.9);
                self.cues.push(Cue::SuperHit(nose));
                self.cues.push(Cue::Horn(nose));
                return;
            }
            // Riding on the roof.
            self.ride_roof(i, dt);
        } else {
            // Braced: your heels in the road, the whole thing on your hands.
            let b = &mut self.bigs[i];
            b.k -= dt * 0.2;
            let speed = cruise * (1.0 - b.k).clamp(0.08, 1.0) * 0.8;
            b.vel.x = dir * speed;
            b.pos.x += b.vel.x * dt;
            let nx = b.pos.x;
            if self.mash(inp) {
                self.bigs[i].k += 0.078;
            }
            let k = self.bigs[i].k;
            self.player.state = PState::Clash;
            self.player.m.pos = vec2(nx + dir * 9.0, g);
            self.player.m.vel = Vec2::ZERO;
            self.player.facing = -dir;
            self.trauma = self.trauma.max(0.42);
            self.prompt = Some(("HOLD IT".into(), k));
            // The road comes up under your feet.
            let foot = vec2(nx + dir * 14.0, g);
            if self.tick % 4 == 0 {
                self.world.blast(foot.x, foot.y + 2.0, 5.0, 125.0, vec2(dir * 220.0, -240.0));
                self.cues.push(Cue::Grind(foot));
            }
            for _ in 0..3 {
                let r = self.rng.f();
                self.world.parts_push(Particle { x: foot.x, y: foot.y - 2.0, vx: dir * (120.0 + 300.0 * r), vy: -60.0 - 200.0 * self.rng.f(), col: 0xffc060, kind: PK::Spark, mat: AIR, life: 0.3 + r * 0.4, size: 1 });
            }
            let edge = nx < self.road.0 + 60.0 || nx > self.road.1 - 60.0;
            if k >= 1.0 || edge {
                self.let_go();
                self.wreck_train(i, 1.0);
                self.player.m.vel = vec2(dir * 60.0, -40.0);
                self.player.iframes = 1.0;
                return;
            }
            if k <= 0.0 {
                self.let_go();
                self.player.iframes = 0.0;
                self.player.hurt(26.0, vec2(dir * 900.0, -620.0));
                let b = &mut self.bigs[i];
                b.phase = BPhase::Live;
                b.cool = 1.5;
                self.shake(0.8);
                self.cues.push(Cue::PunchHeavy(nose));
                self.bonus_text(nose - vec2(0.0, 50.0), "IT WENT THROUGH YOU", 0xff5040);
            }
        }
        let nose = self.bigs[i].pos;
        let v = self.bigs[i].vel.x;
        // What it meets.
        let (a, b) = if dir > 0.0 { (nose.x - 40.0, nose.x + 8.0) } else { (nose.x - 8.0, nose.x + 40.0) };
        self.mangle(vec2(a, g - CAR_H), vec2(b, g + 4.0), vec2(v * 1.3, -260.0), 260.0, false);
        self.shunt(vec2(a, g - CAR_H), vec2(b, g + 2.0), vec2(v * 1.2, -420.0), 160.0, false);
        self.plough(nose + vec2(dir * 6.0, -20.0), 20.0, 170.0, vec2(v, -200.0));
        self.hit_rivals(vec2(a, g - CAR_H - 10.0), vec2(b, g + 4.0), 480.0, vec2(v * 1.6, -420.0));
        if self.tick % 9 == 0 {
            self.cues.push(Cue::Rumble(nose, 0.35));
            let d = (self.cam.x - nose.x).abs();
            self.shake((0.16 - d / 4000.0).max(0.0));
        }
        if self.bigs[i].cool < -4.0 && self.tick % 200 == 0 {
            self.cues.push(Cue::Horn(nose));
        }
        // Off the end of the map: round again (the freight's away for good).
        let tail = nose.x - dir * CAR_W * 5.0;
        if (dir > 0.0 && tail > self.world.w as f32 + 100.0) || (dir < 0.0 && tail < -100.0) {
            let b = &mut self.bigs[i];
            if variant == 1 {
                b.phase = BPhase::Gone;
            } else {
                b.dir = -dir;
                b.pos.x = nose.x - dir * 200.0;
                b.vel.x = -dir * cruise;
                b.cool = 0.0;
            }
        }
    }

    pub(crate) fn wreck_train(&mut self, i: usize, k: f32) {
        let b = &mut self.bigs[i];
        if b.phase == BPhase::Wreck {
            return;
        }
        let (nose, dir, variant) = (b.pos, b.dir, b.variant);
        let speed = b.goal_x;
        b.phase = BPhase::Wreck;
        b.yours = true;
        b.t = 0.0;
        for c in 0..5 {
            let r = self.rng.f();
            let at = vec2(nose.x - dir * (CAR_W * (c as f32 + 0.5)), nose.y - CAR_H * 0.5);
            // The front one stands on its nose, the rest climb over it.
            let f = c as f32;
            let vel = vec2(dir * (speed * 0.35 + f * 95.0 + r * 60.0), -(260.0 + 70.0 * f + 160.0 * r)) * k;
            self.bigs[i].parts.push(Part { pos: at, vel, ang: 0.0, av: dir * (0.8 + r * 2.2) * if c % 2 == 0 { 1.0 } else { -0.7 }, w: CAR_W, h: CAR_H - 6.0, look: variant, still: 0.0 });
        }
        // One of the regular services only counts if a stage is asking for a train.
        if !self.bigs[i].tube || self.dir.as_ref().map(|d| d.def.goals.iter().any(|g| matches!(g, Goal::Do { what, .. } if what == "train"))).unwrap_or(false) {
            self.count("train", 1.0);
        }
        self.stats.souls += 5;
        self.impact(nose - vec2(0.0, 20.0), 0.11);
        self.slowmo = self.slowmo.max(0.9);
        self.slow_k = 0.28;
        self.shake(1.0);
        self.cues.push(Cue::Explosion(nose, 1.0));
        self.cues.push(Cue::Creak(nose));
        self.fx.push(Fx::Ring { at: nose, r: 8.0, max: 260.0, t: 0.5, col: 0xffe0c0 });
        self.style.add_bonus(300.0);
        // Everyone on board leaves by the windows.
        self.throw_people(nose - vec2(dir * 30.0, 30.0), 12, vec2(dir * 480.0, -260.0), CAR_W * 2.0 * -dir);
        for c in 0..3 {
            let at = nose - vec2(dir * (60.0 + 120.0 * c as f32), 20.0);
            self.booms.push((at, 14.0, 130.0, 0.5 + 0.35 * c as f32));
        }
        if variant == 1 {
            self.drop_relic(nose - vec2(dir * 40.0, 30.0));
        }
        self.news.push(match variant {
            1 => "FREIGHT 'DELAYED DUE TO AN INCIDENT ON THE LINE'",
            2 => "ROYAL TRAIN: PALACE 'AWARE OF REPORTS'",
            3 => "UNDERGROUND: GOOD SERVICE ON ALL OTHER LINES. THERE ARE NO OTHER LINES",
            _ => "TRAM SERVICE SUSPENDED. REPLACEMENT BUSES ALSO SUSPENDED",
        }.into());
    }

    /// What's left of a peer was on board, if this stage wants it.
    fn drop_relic(&mut self, at: Vec2) {
        if !self.stats.relic && self.dir.as_ref().map(|d| d.def.goals.iter().any(|g| matches!(g, Goal::Do { what, .. } if what == "relic"))).unwrap_or(false) {
            self.relic = Some((at, vec2(0.0, -320.0)));
        }
    }

    /// Passengers, thrown.
    fn throw_people(&mut self, at: Vec2, n: usize, vel: Vec2, spread: f32) {
        let mut cues = std::mem::take(&mut self.cues);
        self.people.method = How::Crush;
        for k in 0..n {
            let f = k as f32 / n.max(1) as f32;
            let p = at + vec2(spread * f, -self.rng.f() * 14.0);
            let i = self.people.spawn(Role::Civ, p.x, p.y + 20.0);
            let v = vec2(vel.x * self.rng.range(0.5, 1.3), vel.y * self.rng.range(0.5, 1.5));
            self.people.hurt(i, p, v, if k % 3 == 0 { 170.0 } else { 70.0 }, &mut self.world, &mut cues, true);
        }
        cues.truncate(cues.len().min(40));
        self.cues = cues;
    }

    // ------------------------------------------------------------ the airliner

    fn step_plane(&mut self, i: usize, inp: &Input, dt: f32) {
        let g = self.ground();
        let phase = self.bigs[i].phase;
        if phase == BPhase::Wreck {
            self.step_parts(i, dt);
            return;
        }
        // Held up by somebody.
        if phase == BPhase::Wait {
            let Some(ri) = self.bigs[i].holder.filter(|r| *r < self.rivals.len()) else {
                self.bigs[i].phase = BPhase::Loose;
                return;
            };
            let bob = (self.bigs[i].t * 1.7).sin() * 4.0;
            let b = &mut self.bigs[i];
            b.pos.y += (g - 128.0 + bob - b.pos.y) * (dt * 1.6).min(1.0);
            b.ang = b.dir * 0.05 * (b.t * 1.1).sin();
            let under = b.pos + vec2(0.0, 13.0 + 40.0);
            let r = &mut self.rivals[ri];
            let down = !r.fighting() || r.stagger > 0.0 || self.bigs[i].hp <= 0.0;
            if !down {
                r.m.pos = under;
                r.m.vel = Vec2::ZERO;
                r.state = RState::Recover { t: 0.5 };
                r.facing = if self.player.m.pos.x > under.x { 1.0 } else { -1.0 };
                r.since_hit = 9.0;
                self.prompt = Some(("HE CAN'T LET GO. HIT HIM.".into(), -1.0));
                // Every blow he takes goes into his arms.
                let hf = r.hit_flash;
                if hf > 0.09 {
                    self.bigs[i].hp -= 46.0;
                    self.shake(0.25);
                    self.cues.push(Cue::Creak(under));
                }
            } else {
                let b = &mut self.bigs[i];
                b.phase = BPhase::Loose;
                b.yours = true;
                b.vel = vec2(b.dir * 60.0, 60.0);
                self.slowmo = self.slowmo.max(0.9);
                self.slow_k = 0.3;
                self.impact(under, 0.08);
                self.cues.push(Cue::Creak(under));
                self.bonus_text(under - vec2(0.0, 40.0), "HE DROPPED IT", 0xffd060);
            }
            return;
        }
        let pos = self.bigs[i].pos;
        let you = self.player.chest();
        if phase == BPhase::Live {
            // Down slowly, engines gone, until you take it.
            let b = &mut self.bigs[i];
            b.vel.y = 20.0 + b.t * 1.5;
            let near = (you.x - pos.x).abs() < PLANE_L * 0.5 + 6.0 && (you.y - pos.y).abs() < 34.0;
            if near && self.cut.is_none() && self.player.alive() && !matches!(self.player.state, PState::Clash) && self.duel.is_none() {
                self.player.drop_held();
                self.reveal();
                self.player.state = PState::Clash;
                let b = &mut self.bigs[i];
                b.phase = BPhase::Brace;
                b.yours = true;
                b.t = 0.0;
                b.k = ((you.x - pos.x) / PLANE_L).clamp(-0.5, 0.5);
                self.impact(you, 0.05);
                self.shake(0.6);
                self.cues.push(Cue::PunchHeavy(you));
                self.cues.push(Cue::Creak(you));
            } else {
                self.prompt = Some(("GET UP TO IT. TAKE HOLD.".into(), -1.0));
            }
        } else if phase == BPhase::Brace {
            let ax = inp.axis();
            let b = &mut self.bigs[i];
            b.vel += vec2(ax.x * 300.0, if ax.y > 0.0 { ax.y * 460.0 } else { ax.y * 260.0 } + 26.0) * dt;
            b.vel.x = b.vel.x.clamp(-380.0, 380.0);
            b.vel.y = b.vel.y.clamp(-130.0, 330.0);
            if b.vel.x.abs() > 30.0 {
                b.dir = b.vel.x.signum();
            }
            let at = b.pos + vec2(b.k * PLANE_L, 13.0 + 24.0);
            self.player.state = PState::Clash;
            self.player.m.pos = at;
            self.player.m.vel = Vec2::ZERO;
            self.player.flying = true;
            self.prompt = Some(("STEER IT".into(), -1.0));
            self.trauma = self.trauma.max(0.22);
        } else {
            self.bigs[i].vel.y += 700.0 * dt;
        }
        let b = &mut self.bigs[i];
        b.pos += b.vel * dt;
        if b.pos.y < 4.0 {
            b.pos.y = 4.0;
            b.vel.y = b.vel.y.max(0.0);
        }
        let tilt = (b.vel.y / b.vel.x.abs().max(80.0)).atan().clamp(-0.5, 0.9) * b.dir;
        b.ang += (tilt - b.ang) * (dt * 3.0).min(1.0);
        let (pos, vel) = (b.pos, b.vel);
        let fwd = Vec2::from_angle(b.ang) * b.dir;
        // Smoke off the wings.
        if self.tick % 2 == 0 {
            let e = pos - fwd * 10.0 + vec2(0.0, 6.0);
            let fire = self.rng.chance(0.35);
            self.world.parts_push(Particle { x: e.x, y: e.y, vx: self.rng.sym() * 20.0, vy: -30.0, col: if fire { 0xff9030 } else { 0x2c2828 }, kind: PK::Smoke, mat: AIR, life: 1.2 + self.rng.f(), size: 3 });
        }
        if self.tick % 14 == 0 {
            self.cues.push(Cue::Rumble(pos, 0.4));
        }
        // Does any of it touch?
        let mut hit = pos.y > g - 18.0;
        for k in -2..=4 {
            let q = pos + fwd * (k as f32 * PLANE_L * 0.12);
            if self.world.body_blocked(q.x as i32, q.y as i32) || q.y > g - 12.0 {
                hit = true;
            }
        }
        if pos.x < -200.0 || pos.x > self.world.w as f32 + 200.0 {
            self.let_go();
            self.bigs[i].phase = BPhase::Gone;
            return;
        }
        if !hit || self.cut.is_some() {
            return;
        }
        // Down.
        if phase == BPhase::Brace {
            self.let_go();
            self.player.m.vel = vec2(-vel.x * 0.3, -420.0);
            self.player.iframes = 2.4;
            if let Some(p) = self.player.m.free_spot(&self.world) {
                self.player.m.pos = p;
            }
        }
        let goal = self.bigs[i].goal_x;
        let nose = pos + fwd * PLANE_L * 0.45;
        for k in 0..6 {
            let at = nose - fwd * (k as f32 * PLANE_L * 0.17) + vec2(0.0, 6.0);
            self.booms.push((at, 38.0, 330.0, 0.02 + 0.13 * k as f32));
        }
        let b = &mut self.bigs[i];
        b.phase = BPhase::Wreck;
        b.t = 0.0;
        let held = b.holder.is_some();
        for k in 0..4 {
            let f = k as f32;
            let v = vel * (0.9 - 0.12 * f) + vec2(self.rng.sym() * 120.0, -180.0 - 160.0 * self.rng.f());
            let part = Part { pos: nose - fwd * (28.0 + f * 56.0), vel: v, ang: self.bigs[i].ang, av: self.rng.sym() * 3.0, w: if k == 3 { 40.0 } else { 62.0 }, h: if k == 3 { 34.0 } else { 24.0 }, look: 10 + k as u8, still: 0.0 };
            self.bigs[i].parts.push(part);
        }
        self.throw_people(pos, 14, vec2(vel.x * 1.2, -340.0), 60.0);
        if self.bigs[i].variant == 1 {
            self.drop_relic(pos - vec2(0.0, 30.0));
        }
        let near = held || (nose.x - goal).abs() < 230.0 || (pos.x - goal).abs() < 230.0;
        if near {
            self.count("plane", 1.0);
            self.stats.souls += 5;
            self.style.add_bonus(400.0);
        } else {
            self.bonus_text(pos - vec2(0.0, 40.0), "WIDE OF THE MARK", 0xff8060);
        }
        self.flash = 0.8;
        self.shake(1.0);
        self.impact(nose, 0.1);
        self.slowmo = self.slowmo.max(0.8);
        self.slow_k = 0.35;
        self.cues.push(Cue::Explosion(nose, 1.0));
        self.cues.push(Cue::Boom(nose));
        self.news.push("AIRCRAFT DOWN OVER PEYLEOFSHIRE: TRAVELLERS ADVISED TO CHECK BEFORE FLYING".into());
        self.hit_rivals(pos - vec2(120.0, 90.0), pos + vec2(120.0, 90.0), 520.0, vec2(vel.x, -500.0));
    }

    // ------------------------------------------------------------ the wheel and the bell

    /// What a rolling thing runs over: people at its foot and in its path, cars, walls.
    fn roll_over(&mut self, i: usize, r: f32) {
        let b = &self.bigs[i];
        let (pos, vel, by) = (b.pos, b.vel, b.yours);
        let s = vel.x.signum();
        let foot = pos.y + r;
        if vel.x.abs() > 40.0 {
            let half = r * 0.42;
            let dead = self.mangle(vec2(pos.x - half * 0.6, foot - 50.0), vec2(pos.x + half * 0.6, foot + 6.0), vec2(vel.x * 0.6, 200.0), 420.0, by);
            // Caught by the leading edge and flung.
            let lead = vec2(pos.x + s * r * 0.72, foot - r * 0.3);
            let more = self.mangle(lead - vec2(12.0, 26.0), lead + vec2(12.0, 30.0), vec2(vel.x * 1.5, -300.0), 150.0, by);
            if dead + more > 0 {
                self.shake(0.12);
                self.world.splat(vec2(pos.x, foot - 1.0), 9.0, 90);
            }
            self.shunt(vec2(pos.x - half, foot - 60.0), vec2(pos.x + r * 0.8, foot + 2.0), vec2(vel.x * 1.2, -300.0), 130.0, by);
        }
        let mut n = 0;
        for a in [-0.1f32, 0.5, 1.1] {
            let q = pos + vec2(s * a.cos(), -a.sin()) * r * 0.96;
            n += self.plough(q, if r > 40.0 { 22.0 } else { 14.0 }, 260.0, vel * 0.7);
        }
        if n > 0 {
            let b = &mut self.bigs[i];
            if b.yours || b.vel.x.abs() > 260.0 {
                b.vel.x *= 1.0 - (n as f32 / if r > 40.0 { 26000.0 } else { 9000.0 }).min(0.12);
            }
            self.shake(0.12);
            if self.tick % 5 == 0 {
                self.cues.push(Cue::Smash(pos + vec2(s * r, 0.0), 0.8));
            }
        }
        if self.hit_rivals(pos - vec2(r * 0.9, r * 0.9), pos + vec2(r * 0.9, r * 1.1), 420.0, vec2(vel.x * 2.0, -420.0)) {
            self.bigs[i].vel.x *= 0.5;
        }
    }

    fn step_wheel(&mut self, i: usize, inp: &Input, dt: f32) {
        let g = self.ground();
        let phase = self.bigs[i].phase;
        self.step_parts_gondolas(i, dt);
        match phase {
            BPhase::Wait => {
                self.bigs[i].ang += dt * 0.12;
                self.prompt = Some(("BREAK THE AXLE".into(), 1.0 - self.bigs[i].hp / self.bigs[i].max_hp));
            }
            BPhase::Loose => {
                let b = &mut self.bigs[i];
                let floor = g - WHEEL_R;
                b.vel.y += 900.0 * dt;
                b.pos += b.vel * dt;
                if b.pos.y > floor {
                    b.pos.y = floor;
                    b.vel.y = 0.0;
                }
                b.vel.x *= 1.0 - dt * 0.045;
                b.ang += b.vel.x / WHEEL_R * dt;
                let (pos, vel) = (b.pos, b.vel);
                if vel.x.abs() < 60.0 {
                    b.cool = b.cool.min(0.0);
                }
                // Bowling at you: brace and send it back.
                let to = self.player.m.pos.x - pos.x;
                if vel.x.abs() > 190.0 && to * vel.x > 0.0 && to.abs() < WHEEL_R * 0.8 && self.player.m.pos.y > g - 60.0 && !self.bigs[i].yours && self.player.state != PState::Clash && self.player.alive() && self.cut.is_none() {
                    self.player.drop_held();
                    self.reveal();
                    self.player.flying = false;
                    self.player.state = PState::Clash;
                    self.bigs[i].phase = BPhase::Brace;
                    self.bigs[i].k = 0.4;
                    self.impact(self.player.chest(), 0.06);
                    self.shake(0.8);
                    self.cues.push(Cue::SuperHit(self.player.chest()));
                    return;
                }
                self.roll_over(i, WHEEL_R);
                if self.tick % 11 == 0 && vel.x.abs() > 60.0 {
                    self.cues.push(Cue::Rumble(pos, 0.3));
                    self.shake(0.08);
                }
                let b = &mut self.bigs[i];
                if b.yours && b.vel.x.abs() < 300.0 {
                    self.prompt = Some(("KICK IT ON".into(), -1.0));
                }
                let b = &mut self.bigs[i];
                if (b.pos.x < 40.0 && b.vel.x < 0.0) || (b.pos.x > self.road.1 - 20.0 && b.vel.x > 0.0) {
                    b.vel.x *= -0.7;
                }
                // Out of go: it leans, and falls flat.
                if b.vel.x.abs() < 12.0 && b.t > 6.0 {
                    b.phase = BPhase::Wreck;
                    b.t = 0.0;
                    let at = vec2(b.pos.x, g);
                    self.thud(at, 1.0);
                    self.mangle(at - vec2(WHEEL_R, 30.0), at + vec2(WHEEL_R, 4.0), vec2(0.0, 300.0), 300.0, true);
                    self.cues.push(Cue::Creak(at));
                }
            }
            BPhase::Brace => {
                let b = &mut self.bigs[i];
                let s = b.vel.x.signum();
                b.k -= dt * 0.22;
                b.pos.x += b.vel.x * 0.35 * dt;
                b.ang += b.vel.x / WHEEL_R * dt * 0.8;
                let x = b.pos.x + s * WHEEL_R * 0.62;
                if self.mash(inp) {
                    self.bigs[i].k += 0.085;
                }
                self.player.state = PState::Clash;
                self.player.m.pos = vec2(x, g);
                self.player.m.vel = Vec2::ZERO;
                self.player.facing = -s;
                self.trauma = self.trauma.max(0.35);
                let k = self.bigs[i].k;
                self.prompt = Some(("SEND IT BACK".into(), k));
                if self.tick % 5 == 0 {
                    self.world.blast(x, g + 2.0, 4.0, 125.0, vec2(s * 160.0, -200.0));
                    self.cues.push(Cue::Grind(vec2(x, g)));
                }
                if k >= 1.0 || k <= 0.0 {
                    let won = k >= 1.0;
                    self.let_go();
                    let b = &mut self.bigs[i];
                    b.phase = BPhase::Loose;
                    b.t = 0.0;
                    b.yours = won;
                    if won {
                        b.vel.x = -s * 520.0;
                        let at = self.player.chest();
                        self.count("wheel", 1.0);
                        self.impact(at, 0.09);
                        self.shake(1.0);
                        self.cues.push(Cue::SuperHit(at));
                        self.player.iframes = 0.8;
                    } else {
                        self.player.m.pos.x -= s * WHEEL_R * 1.4;
                        self.player.iframes = 0.0;
                        self.player.hurt(24.0, vec2(-s * 500.0, -300.0));
                        self.bigs[i].yours = true;
                    }
                }
            }
            _ => {}
        }
    }

    /// Gondolas shaken off a rolling wheel.
    fn step_parts_gondolas(&mut self, i: usize, dt: f32) {
        let b = &self.bigs[i];
        if b.phase == BPhase::Loose && b.vel.x.abs() > 120.0 && self.tick % 40 == 0 {
            let on: Vec<usize> = (0..b.parts.len()).filter(|k| b.parts[*k].look == 20).collect();
            if on.len() > 3 {
                let k = on[(self.tick as usize / 40) % on.len()];
                let (a, pos, vel) = (b.ang + b.parts[k].ang, b.pos, b.vel);
                let at = pos + Vec2::from_angle(a) * WHEEL_R;
                let p = &mut self.bigs[i].parts[k];
                p.look = 21;
                p.pos = at;
                p.vel = vec2(vel.x * 1.2 + self.rng.sym() * 120.0, -200.0 - 140.0 * self.rng.f());
                p.ang = 0.0;
                p.av = self.rng.sym() * 7.0;
                let v = p.vel;
                self.throw_people(at, 2, v, 8.0);
            }
        }
        // Only the loose ones tumble.
        let parts = std::mem::take(&mut self.bigs[i].parts);
        let (on, off): (Vec<Part>, Vec<Part>) = parts.into_iter().partition(|p| p.look == 20);
        self.bigs[i].parts = off;
        self.step_parts(i, dt);
        self.bigs[i].parts.extend(on);
    }

    fn step_bell(&mut self, i: usize, dt: f32) {
        let g = self.ground();
        const R: f32 = 17.0;
        let b = &mut self.bigs[i];
        match b.phase {
            BPhase::Wait => {
                b.ang = (b.t * 2.4).sin() * 0.5;
                let at = b.pos;
                if (b.t * 2.4 / std::f32::consts::PI).fract() < dt * 2.4 / std::f32::consts::PI && b.t < 30.0 {
                    self.cues.push(Cue::Bell(at));
                }
                // The spire it hangs in has gone.
                let held = (0..46).any(|d| self.world.walk_blocked(at.x as i32 - 20, at.y as i32 + d * 4) || self.world.walk_blocked(at.x as i32 + 20, at.y as i32 + d * 4));
                if !held {
                    self.bigs[i].phase = BPhase::Loose;
                    self.bigs[i].yours = true;
                    self.count("bell", 1.0);
                }
            }
            BPhase::Loose => {
                b.vel.y += 1200.0 * dt;
                b.pos += b.vel * dt;
                b.ang += b.vel.x / R * dt;
                b.vel.x *= 1.0 - dt * 0.25;
                let (pos, vel) = (b.pos, b.vel);
                let floor = self.world.surface_below(pos.x as i32, (pos.y - R) as i32, 60).map(|y| y as f32).unwrap_or(g + 60.0).min(g);
                if pos.y > floor - R && vel.y > 0.0 {
                    let b = &mut self.bigs[i];
                    b.pos.y = floor - R;
                    b.vel.y = if vel.y > 200.0 { -vel.y * 0.35 } else { 0.0 };
                    if vel.y > 220.0 {
                        self.cues.push(Cue::Bell(pos));
                        self.world.blast(pos.x, floor + 1.0, 12.0, 160.0, vec2(0.0, 100.0));
                        self.thud(vec2(pos.x, floor), (vel.y / 900.0).min(0.9));
                        self.mangle(pos - vec2(24.0, 30.0), pos + vec2(24.0, 26.0), vec2(0.0, 500.0), 700.0, true);
                    }
                }
                self.roll_over(i, R);
                let b = &mut self.bigs[i];
                if (b.pos.x < 30.0 && b.vel.x < 0.0) || (b.pos.x > self.road.1 - 20.0 && b.vel.x > 0.0) {
                    b.vel.x *= -0.7;
                }
                if b.vel.length() < 60.0 {
                    self.prompt = Some(("ROLL IT AT THEM".into(), -1.0));
                }
            }
            _ => {}
        }
    }

    // ------------------------------------------------------------ catch, carry, throw

    fn step_slab(&mut self, i: usize, inp: &Input, dt: f32) {
        let g = self.ground();
        let (w, h) = slab_size(self.bigs[i].variant);
        let phase = self.bigs[i].phase;
        match phase {
            BPhase::Live => {
                let b = &mut self.bigs[i];
                b.vel.y = (b.vel.y + 210.0 * self.world.grav_k.max(0.5) * dt).min(260.0);
                b.pos.y += b.vel.y * dt;
                b.ang = (b.t * 0.7).sin() * 0.12;
                // It drifts your way: it's yours to catch.
                b.pos.x += (self.player.m.pos.x - b.pos.x).clamp(-60.0, 60.0) * dt;
                let pos = b.pos;
                let head = self.player.m.pos.y - PH as f32;
                let under = (self.player.m.pos.x - pos.x).abs() < w * 0.45 && pos.y + h * 0.5 > head - 3.0 && pos.y < head + 10.0;
                self.prompt = Some(("GET UNDER IT".into(), -1.0));
                if under && self.player.alive() && self.cut.is_none() && self.player.state != PState::Clash {
                    self.player.drop_held();
                    self.reveal();
                    self.player.flying = false;
                    self.player.state = PState::Clash;
                    let b = &mut self.bigs[i];
                    b.phase = BPhase::Brace;
                    b.k = 0.4;
                    self.impact(self.player.head(), 0.07);
                    self.shake(0.9);
                    self.cues.push(Cue::SuperHit(self.player.head()));
                    self.thud(self.player.m.pos, 0.7);
                } else if pos.y + h * 0.5 >= g {
                    self.land_slab(i, 1.0);
                    self.bigs[i].phase = BPhase::Wreck;
                    self.bigs[i].t = 0.0;
                }
            }
            BPhase::Brace => {
                self.bigs[i].k -= dt * 0.2;
                if self.mash(inp) {
                    self.bigs[i].k += 0.085;
                }
                let k = self.bigs[i].k;
                let feet = self.player.m.pos;
                self.player.state = PState::Clash;
                self.player.m.vel = Vec2::ZERO;
                self.bigs[i].pos = vec2(feet.x, feet.y - PH as f32 * (0.62 + 0.38 * k.clamp(0.0, 1.0)) - h * 0.5 - 3.0);
                self.trauma = self.trauma.max(0.3);
                self.prompt = Some(("TAKE THE WEIGHT".into(), k));
                if self.tick % 8 == 0 {
                    self.world.blast(feet.x, feet.y + 3.0, 5.0, 125.0, vec2(0.0, 120.0));
                    self.cues.push(Cue::Grind(feet));
                }
                if k >= 1.0 {
                    self.let_go();
                    self.bigs[i].phase = BPhase::Carried;
                    self.bigs[i].cool = 0.25;
                    self.count("slab", 1.0);
                    self.cues.push(Cue::QteGood);
                    self.bonus_text(self.player.head() - vec2(0.0, h + 20.0), "HELD", 0x60e0d0);
                } else if k <= 0.0 {
                    self.let_go();
                    self.player.iframes = 0.0;
                    self.player.hurt(30.0, vec2(-self.player.facing * 500.0, -100.0));
                    self.bigs[i].phase = BPhase::Loose;
                    self.bigs[i].vel = Vec2::ZERO;
                    self.bigs[i].yours = true;
                }
            }
            BPhase::Carried => {
                // Over your head: slow, and one throw.
                let p = &mut self.player;
                p.m.vel.x = p.m.vel.x.clamp(-150.0, 150.0);
                p.flying = false;
                let at = p.m.pos - vec2(0.0, PH as f32 + h * 0.5 + 3.0);
                let (aim, alive) = (p.aim, p.alive());
                p.punch_buf = 0.0;
                let b = &mut self.bigs[i];
                b.pos = at;
                b.ang *= 1.0 - dt * 6.0;
                self.prompt = Some(("THROW IT".into(), -1.0));
                if (inp.punch_p || inp.grab_p || inp.slam_p) && b.cool <= 0.0 || !alive {
                    b.phase = BPhase::Loose;
                    b.vel = aim * 860.0 + vec2(0.0, -160.0);
                    b.yours = true;
                    b.t = 0.0;
                    b.ang = 0.0;
                    self.cues.push(Cue::Whoosh(at));
                    self.shake(0.3);
                }
            }
            BPhase::Loose => {
                let b = &mut self.bigs[i];
                b.vel.y += 1000.0 * self.world.grav_k * dt;
                b.pos += b.vel * dt;
                b.ang += b.vel.x * 0.004 * dt;
                let (pos, vel) = (b.pos, b.vel);
                self.mangle(pos - vec2(w * 0.5, h * 0.5), pos + vec2(w * 0.5, h * 0.5), vel * 0.8, 320.0, true);
                self.shunt(pos - vec2(w * 0.5, h * 0.5), pos + vec2(w * 0.5, h * 0.5), vel, 200.0, true);
                self.hit_rivals(pos - vec2(w * 0.5, h * 0.5), pos + vec2(w * 0.5, h * 0.5), 460.0, vel * 1.2);
                self.strike_bigs(pos, w * 0.4, 160.0 * DT * 10.0, vel.normalize_or_zero(), 300.0);
                let n = self.plough(pos + vel.normalize_or_zero() * w * 0.35, h * 0.6, 280.0, vel * 0.5);
                if n > 0 {
                    self.bigs[i].vel *= 0.94;
                }
                if pos.y + h * 0.5 >= g {
                    self.land_slab(i, 1.0);
                    self.bigs[i].phase = BPhase::Wreck;
                    self.bigs[i].t = 0.0;
                }
            }
            _ => self.step_parts(i, dt),
        }
    }

    fn land_slab(&mut self, i: usize, k: f32) {
        let g = self.ground();
        let b = &self.bigs[i];
        let (w, h) = slab_size(b.variant);
        let (pos, vel, variant, yours) = (b.pos, b.vel, b.variant, b.yours);
        self.mangle(vec2(pos.x - w * 0.6, g - h - 20.0), vec2(pos.x + w * 0.6, g + 4.0), vec2(vel.x * 0.5, 400.0), 500.0, yours);
        self.world.blast(pos.x, g, 26.0, 260.0, vec2(0.0, 200.0));
        self.thud(vec2(pos.x, g), k);
        self.impact(pos, 0.05);
        self.cues.push(Cue::Smash(pos, 1.0));
        for s in [-1.0f32, 1.0] {
            let av = self.rng.sym() * 2.0;
            self.bigs[i].parts.push(Part { pos: pos + vec2(s * w * 0.25, 0.0), vel: vec2(vel.x * 0.5 + s * 60.0, -140.0), ang: 0.0, av, w: w * 0.5, h, look: 30 + variant, still: 0.0 });
        }
    }

    // ------------------------------------------------------------ the beam, the sea, the fire

    fn step_tractor(&mut self, i: usize, dt: f32) {
        let g = self.ground();
        let b = &mut self.bigs[i];
        if (b.pos.x - b.goal_x) * b.dir > 380.0 || b.pos.x < self.road.0 + 60.0 && b.dir < 0.0 || b.pos.x > self.road.1 - 60.0 && b.dir > 0.0 {
            b.dir = -b.dir;
        }
        b.vel.x += (b.dir * 48.0 - b.vel.x) * dt;
        b.pos.x += b.vel.x * dt;
        let x = b.pos.x;
        self.prompt = Some(("PUT THEM IN THE BEAM".into(), -1.0));
        let mut took = 0;
        let mut stuck = Vec::new();
        for p in self.people.list.iter_mut() {
            if p.gone || p.held {
                continue;
            }
            let c = if p.ragdoll { p.body.p[CHEST] } else { p.chest() };
            if (c.x - x).abs() > 30.0 || c.y > g + 10.0 {
                continue;
            }
            if !p.ragdoll {
                p.ragdoll = true;
                p.down_t = 0.0;
                p.fear = 3.0;
            }
            // Up, and gathered to the middle.
            let want = vec2((x - c.x) * 2.5, -170.0);
            for k in 0..p.body.p.len() {
                let v = (p.body.p[k] - p.body.o[k]) / DT;
                p.body.o[k] = p.body.p[k] - v.lerp(want, 0.2) * DT + vec2(0.0, G_BODY * DT * DT);
            }
            p.body.asleep = false;
            p.down_t = 0.0;
            if self.tick % 6 == 0 && c.y > 100.0 {
                stuck.push(c - vec2(0.0, 14.0));
            }
            if c.y < 96.0 {
                p.gone = true;
                if p.alive {
                    p.alive = false;
                    p.counted = true;
                    if p.role.is_force() { self.stats.force_kills += 1 } else { self.stats.civ_kills += 1 }
                }
                took += 1;
            }
        }
        // Ceilings don't stop it: they go up through them.
        for at in stuck {
            if self.world.body_blocked(at.x as i32, at.y as i32 - 4) || self.world.body_blocked(at.x as i32, at.y as i32 + 4) {
                self.world.blast(at.x, at.y, 11.0, 200.0, vec2(0.0, -160.0));
                self.cues.push(Cue::Smash(at, 0.4));
            }
        }
        if took > 0 {
            self.count("beamed", took as f32);
            self.player.feed(3.0 * took as f32);
            self.cues.push(Cue::Absorb(vec2(x, 100.0)));
            self.style.add_bonus(30.0 * took as f32);
        }
        if self.tick % 80 == 0 {
            self.people.alarm(&self.world, vec2(x, g - 20.0), 300.0, 0.6);
        }
    }

    fn step_tide(&mut self, i: usize, dt: f32) {
        let g = self.ground();
        let b = &mut self.bigs[i];
        b.pos.x += b.vel.x * dt;
        let (x, dir) = (b.pos.x, b.dir);
        let h = WAVE_H;
        self.mangle(vec2(x - 30.0, g - h), vec2(x + 40.0, g + 4.0), vec2(dir * 620.0, -160.0), 40.0, true);
        self.shunt(vec2(x - 24.0, g - h), vec2(x + 34.0, g + 2.0), vec2(dir * 520.0, -200.0), 26.0, true);
        if self.tick % 3 == 0 {
            self.plough(vec2(x - 16.0, g - 26.0), 12.0, 26.0, vec2(dir * 200.0, 0.0));
            self.flood(vec2(x + 60.0, g - 2.0), 1.0, 14);
        }
        for p in self.people.list.iter_mut() {
            if !p.gone && (p.x - x).abs() < 60.0 {
                p.wet = 6.0;
                p.burning = 0.0;
            }
        }
        for _ in 0..4 {
            let r = self.rng.f();
            self.world.parts_push(Particle { x: x - 14.0 + r * 30.0, y: g - h - 4.0 * r, vx: dir * (260.0 + 160.0 * r), vy: -80.0 * r, col: 0xd8ecf4, kind: PK::Dust, mat: AIR, life: 0.4 + r * 0.5, size: 2 });
        }
        if self.tick % 8 == 0 {
            self.cues.push(Cue::Water(vec2(x, g)));
            let d = (self.cam.x - x).abs();
            self.shake((0.2 - d / 2600.0).max(0.0));
        }
        let c = self.player.m.pos;
        if (c.x - x).abs() < 18.0 && self.bigs[i].k == 0.0 {
            if c.y > g - h {
                self.bigs[i].k = 1.0;
                self.player.hurt(24.0, vec2(dir * 980.0, -380.0));
                self.shake(0.7);
            } else {
                self.bigs[i].k = 2.0;
                self.bonus_text(self.player.head() - vec2(0.0, 14.0), "OVER IT", 0xf0f0f0);
                self.style.add_bonus(80.0);
            }
        }
        if (x - c.x) * dir > 620.0 || x < -80.0 {
            // Past you. Again, until it's come as many times as it's coming.
            if self.bigs[i].k == 2.0 || self.bigs[i].k == 1.0 {
                self.count("wave", 1.0);
            }
            let left = self.bigs[i].max_hp - 1.0;
            self.bigs[i].max_hp = left;
            if left >= 1.0 {
                self.bigs[i].k = 0.0;
                self.bigs[i].pos.x = c.x + 900.0;
            } else {
                self.bigs[i].phase = BPhase::Gone;
            }
        }
    }

    fn step_fireball(&mut self, i: usize, dt: f32) {
        let g = self.ground();
        let b = &mut self.bigs[i];
        let dir = b.dir;
        // It gains on you if you get too far ahead, so it's always at your back.
        let ahead = (self.player.m.pos.x - b.pos.x) * dir;
        let speed = (250.0 + b.t * 9.0 + (ahead - 260.0).max(0.0) * 0.5).min(430.0);
        b.vel.x = dir * speed;
        b.pos.x += b.vel.x * dt;
        let (x, end) = (b.pos.x, b.goal_x);
        self.people.method = How::Fire;
        let mut cues = std::mem::take(&mut self.cues);
        for k in 0..self.people.list.len() {
            let p = &self.people.list[k];
            if p.gone || p.held || p.burning > 1.0 {
                continue;
            }
            let c = p.chest();
            if (c.x - x).abs() < 26.0 && c.y > g - 150.0 {
                self.people.hurt(k, c, vec2(dir * 700.0, -260.0), 90.0, &mut self.world, &mut cues, true);
                self.people.list[k].burning = 4.0;
            }
        }
        self.cues = cues;
        self.shunt(vec2(x - 20.0, g - 60.0), vec2(x + 20.0, g + 2.0), vec2(dir * 500.0, -340.0), 140.0, true);
        if self.tick % 5 == 0 {
            self.world.blast(x, g - 30.0 - self.rng.f() * 60.0, 13.0, 92.0, vec2(dir * 260.0, -60.0));
            self.world.ignite(x as i32, g as i32 - 3, 3);
        }
        if self.tick % 12 == 0 {
            self.cues.push(Cue::Explosion(vec2(x, g - 40.0), 0.5));
            self.shake((0.35 - ahead.abs() / 1400.0).max(0.03));
        }
        if ahead < 14.0 && ahead > -60.0 && self.player.alive() && self.player.m.pos.y > g - 170.0 {
            self.player.iframes = 0.0;
            self.player.hurt(34.0 * dt, Vec2::ZERO);
            self.player.m.vel.x = self.player.m.vel.x * 0.9 + dir * 60.0;
        }
        self.prompt = Some(("RUN".into(), -1.0));
        if (x - end) * dir > 0.0 || dir < 0.0 && x < self.road.0 + 40.0 || dir > 0.0 && x > self.road.1 - 40.0 {
            self.bigs[i].phase = BPhase::Gone;
            if self.player.alive() {
                self.count("outrun", 1.0);
            }
        }
    }

    fn step_barrage(&mut self, i: usize, dt: f32) {
        let g = self.ground();
        let b = &mut self.bigs[i];
        // Rings on the road where the next ones land, then the bombs.
        b.k += dt / 0.15;
        while b.k >= 1.0 && b.max_hp > 0.0 {
            b.k -= 1.0;
            b.max_hp -= 1.0;
            let x = b.pos.x;
            b.pos.x += b.dir * 62.0;
            b.parts.push(Part { pos: vec2(x, g), vel: Vec2::ZERO, ang: 0.0, av: 0.0, w: 0.0, h: 0.0, look: 40, still: 0.75 });
        }
        let done = b.max_hp <= 0.0;
        let mut land = Vec::new();
        b.parts.retain_mut(|p| {
            p.still -= dt;
            if p.still <= 0.0 {
                land.push(p.pos);
            }
            p.still > 0.0
        });
        let empty = b.parts.is_empty();
        for at in land {
            self.explode(at - vec2(0.0, 6.0), 24.0, 210.0, false);
        }
        if done && empty {
            self.bigs[i].phase = BPhase::Gone;
            if self.player.alive() {
                self.count("barrage", 1.0);
            }
        } else {
            self.prompt = Some(("GET OFF THE STREET".into(), -1.0));
        }
    }

    // ------------------------------------------------------------ GOLIATH

    fn step_walker(&mut self, i: usize, inp: &Input, dt: f32) {
        let g = self.ground();
        let you = self.player.chest();
        let phase = self.bigs[i].phase;
        if phase == BPhase::Wreck {
            self.step_parts(i, dt);
            return;
        }
        if phase == BPhase::Down {
            let rest = g - 30.0;
            let b = &mut self.bigs[i];
            if b.pos.y < rest {
                b.vel.y += 700.0 * dt;
                b.pos += b.vel * dt;
                b.ang += b.vel.x.signum() * dt * 0.5;
                let pos = b.pos;
                self.plough(pos + vec2(0.0, 24.0), 34.0, 260.0, vec2(0.0, 300.0));
                if self.bigs[i].pos.y >= rest {
                    self.bigs[i].pos.y = rest;
                    self.bigs[i].vel = Vec2::ZERO;
                    self.bigs[i].t = 0.0;
                    let at = vec2(pos.x, g);
                    self.mangle(at - vec2(56.0, 60.0), at + vec2(56.0, 6.0), vec2(0.0, 600.0), 700.0, true);
                    self.thud(at, 1.0);
                    self.impact(at, 0.08);
                    self.cues.push(Cue::Explosion(at, 0.8));
                    self.slowmo = self.slowmo.max(0.4);
                    self.slow_k = 0.3;
                }
                return;
            }
            let near = (you - b.pos).length() < 70.0;
            if b.hp <= 0.0 {
                self.prompt = Some((if near { "E: TEAR OUT THE HEART" } else { "ITS CORE IS OPEN" }.into(), -1.0));
                self.bigs[i].t = self.bigs[i].t.min(1.0);
                if near && inp.use_p {
                    self.kill_walker(i);
                }
                return;
            }
            self.prompt = Some(("HIT THE CORE".into(), 1.0 - b.hp / b.max_hp));
            if b.t > 6.5 {
                // Up again, angrier.
                b.phase = BPhase::Live;
                b.rage += 1;
                b.t = 0.0;
                b.ang = 0.0;
                b.cool = 1.0;
                b.knees = [250.0; 2];
                let x = b.pos.x;
                b.feet = [vec2(x - 30.0, g), vec2(x + 30.0, g)];
                self.cues.push(Cue::Creak(vec2(x, g)));
                self.shake(0.5);
            }
            return;
        }
        // Standing: the body rides over its feet.
        let b = &mut self.bigs[i];
        let mid = (b.feet[0].x + b.feet[1].x) * 0.5;
        b.pos.x += (mid - b.pos.x) * (dt * 4.0).min(1.0);
        let up = g - WALKER_UP + (b.t * 2.0).sin() * 2.0;
        b.pos.y += (up - b.pos.y) * (dt * 3.0).min(1.0);
        b.dir = if you.x > b.pos.x { 1.0 } else { -1.0 };
        let quick = 1.0 + 0.3 * b.rage as f32;
        let (pos, variant) = (b.pos, b.variant);
        if let Some((l, t0, from, to, stomp)) = b.step {
            let t = t0 + dt * quick;
            // A stomp hangs over you, then drops.
            let (lift, dur) = if stomp { (0.75, 0.88) } else { (0.34, 0.5) };
            let foot = if t < lift {
                let k = t / lift;
                let k = k * k * (3.0 - 2.0 * k);
                from.lerp(to, k) - vec2(0.0, (if stomp { 74.0 } else { 34.0 }) * k)
            } else {
                let k = ((t - lift) / (dur - lift)).min(1.0);
                to - vec2(0.0, (if stomp { 74.0 } else { 34.0 }) * (1.0 - k * k))
            };
            b.feet[l] = foot;
            if t >= dur {
                b.feet[l] = to;
                b.step = None;
                let at = to;
                let by = false;
                let half = 20.0;
                self.mangle(at - vec2(half, 44.0), at + vec2(half, 6.0), vec2(0.0, 900.0), 640.0, by);
                self.shunt(at - vec2(half + 10.0, 40.0), at + vec2(half + 10.0, 2.0), vec2(0.0, 300.0), 260.0, by);
                self.world.blast(at.x, at.y + 2.0, if stomp { 15.0 } else { 8.0 }, 150.0, vec2(0.0, 200.0));
                self.thud(at, if stomp { 0.75 } else { 0.4 });
                let d = (self.player.m.pos - at).length();
                if stomp && d < 92.0 && self.player.m.on_ground {
                    let k = 1.0 - d / 92.0;
                    self.player.hurt(10.0 + 34.0 * k, vec2((you.x - at.x).signum() * 620.0, -520.0));
                }
            } else {
                b.step = Some((l, t, from, to, stomp));
                if stomp && t < lift && self.tick % 8 == 0 {
                    self.fx.push(Fx::Ring { at: to, r: 44.0, max: 18.0, t: 0.16, col: 0xff4030 });
                }
            }
        } else {
            let dx = you.x - pos.x;
            let low = you.y > g - 80.0;
            if dx.abs() < 120.0 && low {
                // You're underneath: stamp on you.
                let l = if (you.x - b.feet[0].x).abs() < (you.x - b.feet[1].x).abs() { 0 } else { 1 };
                let to = vec2(you.x.clamp(pos.x - 105.0, pos.x + 105.0), g);
                b.step = Some((l, 0.0, b.feet[l], to, true));
            } else if dx.abs() > 150.0 {
                let l = if b.dir > 0.0 { if b.feet[0].x < b.feet[1].x { 0 } else { 1 } } else if b.feet[0].x > b.feet[1].x { 0 } else { 1 };
                let to = vec2((b.feet[1 - l].x + b.dir * 58.0).clamp(self.road.0 + 40.0, self.road.1 - 40.0), g);
                b.step = Some((l, 0.0, b.feet[l], to, false));
            }
        }
        // Its body goes through whatever's at that height.
        let b = &self.bigs[i];
        let front = b.pos + vec2(b.dir * 34.0, 0.0);
        self.plough(front, 26.0, 230.0, vec2(self.bigs[i].dir * 200.0, 60.0));
        // Guns: a burst, then something that arcs.
        let b = &mut self.bigs[i];
        if b.cool <= 0.0 && self.cut.is_none() && self.player.alive() {
            let from = b.pos + vec2(b.dir * 40.0, 8.0);
            b.k += 1.0;
            let n = b.k as i32;
            if variant == 0 && n % 16 < 12 {
                b.cool = 0.07;
                let to = (you - from).normalize_or(vec2(1.0, 0.0)).rotate(Vec2::from_angle(self.rng.sym() * 0.07));
                self.proj.push(Proj { pos: from, vel: to * 1500.0, kind: ProjK::Bullet { dmg: 4.0 }, life: 1.4 });
                self.fx.push(Fx::Flash { at: from, r: 8.0, t: 0.04 });
                self.cues.push(Cue::Cannon(from));
            } else {
                b.cool = if variant == 0 { 2.0 / quick } else { 2.6 / quick };
                if variant == 0 {
                    b.k = 0.0;
                }
                // Lobbed where you are, with time to not be there.
                let tf = 1.0;
                let v = vec2((you.x - from.x) / tf, (you.y - from.y) / tf - 0.5 * 900.0 * tf);
                self.proj.push(Proj { pos: from, vel: v, kind: ProjK::Bomb, life: 4.0 });
                self.cues.push(Cue::Whoosh(from));
            }
        }
    }

    fn kill_walker(&mut self, i: usize) {
        let b = &mut self.bigs[i];
        let (pos, variant) = (b.pos, b.variant);
        b.phase = BPhase::Wreck;
        b.t = 0.0;
        b.yours = true;
        for k in 0..6 {
            let a = k as f32 * 1.05;
            let v = Vec2::from_angle(a) * vec2(300.0, 1.0).x;
            self.bigs[i].parts.push(Part { pos: pos + v * 0.06, vel: vec2(v.x, -v.y.abs() - 260.0), ang: a, av: v.x * 0.02, w: 34.0 + 10.0 * (k % 3) as f32, h: 18.0, look: 50 + variant, still: 0.0 });
        }
        self.count("walker", 1.0);
        self.stats.souls += 20;
        self.style.add_bonus(600.0);
        self.player.state = PState::Free;
        self.player.iframes = 2.0;
        self.player.bloody = 1.0;
        self.player.feed(40.0);
        self.world.spray_blood(pos, vec2(0.0, -1.0), 90, 420.0);
        self.impact(pos, 0.12);
        self.slowmo = 1.1;
        self.slow_k = 0.22;
        self.shake(1.0);
        for k in 0..5 {
            self.booms.push((pos + vec2(self.rng.sym() * 40.0, self.rng.sym() * 20.0), 20.0, 170.0, 0.25 + 0.2 * k as f32));
        }
        self.cues.push(Cue::Sever(pos));
        self.cues.push(Cue::Creak(pos));
        self.news.push(if variant == 1 { "ST RAGNAR: DIOCESE LAUNCHES APPEAL FOR NEW ST RAGNAR" } else { "£4BN DEFENCE PROJECT 'DELIVERED VALUABLE LEARNINGS'" }.into());
    }

    // ------------------------------------------------------------ everything else

    fn step_balloon(&mut self, i: usize, dt: f32) {
        let g = self.ground();
        let b = &mut self.bigs[i];
        match b.phase {
            BPhase::Live => {
                // Bobbing along over the parade.
                b.pos.x += b.dir * 16.0 * dt;
                b.pos.y = g - 190.0 + (b.t * 0.9).sin() * 8.0;
                b.ang = (b.t * 0.6).sin() * 0.08;
            }
            BPhase::Loose => {
                // Off like a rocket, in no particular direction.
                let turn = (b.t * 5.3).sin() * 5.0 + (b.t * 11.0).cos() * 3.0;
                let v = b.vel.rotate(Vec2::from_angle(turn * dt));
                let speed = 420.0 * (1.0 - b.t / 3.2).max(0.0);
                b.vel = v.normalize_or(vec2(1.0, 0.0)) * speed;
                b.pos += b.vel * dt;
                b.pos.y = b.pos.y.clamp(30.0, g - 20.0);
                b.ang += turn * dt * 1.5;
                let (pos, vel, t) = (b.pos, b.vel, b.t);
                self.mangle(pos - vec2(26.0, 40.0), pos + vec2(26.0, 40.0), vel, 60.0, true);
                self.plough(pos, 12.0, 60.0, vel * 0.3);
                if self.tick % 14 == 0 {
                    self.cues.push(Cue::GasLeak(pos));
                }
                if t > 3.2 {
                    self.bigs[i].phase = BPhase::Wreck;
                    self.bigs[i].t = 0.0;
                }
            }
            _ => {
                b.pos.y = (b.pos.y + 50.0 * dt).min(g - 4.0);
            }
        }
    }

    fn step_ship(&mut self, i: usize, inp: &Input, dt: f32) {
        let g = self.ground();
        let phase = self.bigs[i].phase;
        let variant = self.bigs[i].variant;
        let you = self.player.m.pos;
        match phase {
            // The ferry, getting away: take hold of its stern.
            BPhase::Wait => {
                let b = &mut self.bigs[i];
                b.vel.x = (b.vel.x + dt * 0.6).min(20.0);
                b.pos.x += b.vel.x * dt;
                let stern = b.pos;
                self.prompt = Some(("TAKE HOLD OF THE STERN".into(), -1.0));
                if (you - stern).length() < 60.0 && self.player.alive() && self.player.state != PState::Clash && self.cut.is_none() {
                    self.player.drop_held();
                    self.reveal();
                    self.player.state = PState::Clash;
                    let b = &mut self.bigs[i];
                    b.phase = BPhase::Brace;
                    b.k = 0.3;
                    self.impact(self.player.chest(), 0.05);
                    self.cues.push(Cue::Creak(stern));
                    self.cues.push(Cue::Horn(stern));
                }
            }
            BPhase::Brace if variant == 1 => {
                self.bigs[i].k -= dt * 0.17;
                if self.mash(inp) {
                    self.bigs[i].k += 0.07;
                    self.bigs[i].pos.x -= 2.5;
                }
                let b = &self.bigs[i];
                let (k, stern) = (b.k, b.pos);
                self.player.state = PState::Clash;
                self.player.m.pos = vec2(stern.x - 6.0, g - 6.0);
                self.player.m.vel = Vec2::ZERO;
                self.player.facing = 1.0;
                self.trauma = self.trauma.max(0.25);
                self.prompt = Some(("BRING IT BACK".into(), k));
                if self.tick % 4 == 0 {
                    self.world.parts_push(Particle { x: stern.x + 8.0, y: g - 4.0, vx: self.rng.sym() * 160.0, vy: -160.0 * self.rng.f(), col: 0xd8ecf4, kind: PK::Dust, mat: AIR, life: 0.7, size: 3 });
                }
                if k >= 1.0 {
                    // Over your head and up the beach.
                    self.let_go();
                    let b = &mut self.bigs[i];
                    b.phase = BPhase::Live;
                    b.yours = true;
                    b.dir = -1.0;
                    b.vel = vec2(-420.0, 0.0);
                    b.goal_x = b.pos.x - 1100.0;
                    b.t = 0.0;
                    self.player.m.vel = vec2(60.0, -560.0);
                    self.player.iframes = 1.6;
                    self.impact(stern, 0.1);
                    self.shake(1.0);
                    self.slowmo = self.slowmo.max(0.7);
                    self.slow_k = 0.3;
                    self.cues.push(Cue::SuperHit(stern));
                    self.cues.push(Cue::Creak(stern));
                } else if k <= 0.0 {
                    self.let_go();
                    self.bigs[i].phase = BPhase::Wait;
                    self.player.m.vel = vec2(-300.0, -300.0);
                }
            }
            BPhase::Live | BPhase::Brace => {
                // Ploughing: nothing on the quay stops it. Nearly nothing.
                let dir = self.bigs[i].dir;
                if phase == BPhase::Brace {
                    self.bigs[i].k -= dt * 0.2;
                    if self.mash(inp) {
                        self.bigs[i].k += 0.075;
                    }
                    let k = self.bigs[i].k;
                    let nx = self.bigs[i].pos.x;
                    self.player.state = PState::Clash;
                    self.player.m.pos = vec2(nx + dir * 10.0, g);
                    self.player.m.vel = Vec2::ZERO;
                    self.player.facing = -dir;
                    self.trauma = self.trauma.max(0.5);
                    self.prompt = Some(("STOP THE SHIP".into(), k));
                    let b = &mut self.bigs[i];
                    b.vel.x = dir * 150.0 * (1.0 - k).max(0.1);
                    if self.tick % 4 == 0 {
                        self.world.blast(nx + dir * 14.0, g + 2.0, 6.0, 125.0, vec2(dir * 200.0, -220.0));
                        self.cues.push(Cue::Grind(vec2(nx, g)));
                    }
                    if k >= 1.0 || k <= 0.0 {
                        self.let_go();
                        self.player.iframes = 1.0;
                        if k >= 1.0 {
                            self.bigs[i].vel.x = 0.0;
                            self.settle_ship(i, true);
                            return;
                        }
                        self.player.m.pos.y -= 60.0;
                        self.player.m.vel = vec2(dir * 420.0, -700.0);
                        self.bigs[i].phase = BPhase::Live;
                        self.bigs[i].cool = 2.0;
                        self.bigs[i].vel.x = dir * 170.0;
                    }
                }
                let b = &mut self.bigs[i];
                b.pos.x += b.vel.x * dt;
                let (nose, v, by) = (b.pos, b.vel.x, b.yours);
                // It rides up as it comes ashore.
                b.ang += (-dir * 0.05 - b.ang) * dt;
                if phase == BPhase::Live && !by && (you.x - nose.x) * dir < 16.0 && (you.x - nose.x) * dir > -26.0 && you.y > g - 60.0 && self.bigs[i].cool <= 0.0 && self.player.alive() && self.player.state != PState::Clash && self.cut.is_none() {
                    self.player.drop_held();
                    self.reveal();
                    self.player.flying = false;
                    self.player.state = PState::Clash;
                    self.bigs[i].phase = BPhase::Brace;
                    self.bigs[i].k = 0.4;
                    self.impact(self.player.chest(), 0.07);
                    self.shake(1.0);
                    self.cues.push(Cue::SuperHit(self.player.chest()));
                }
                if self.tick % 3 == 0 {
                    for h in [16.0, 46.0, 78.0] {
                        self.plough(vec2(nose.x + dir * 8.0, g - h), 24.0, 270.0, vec2(v * 1.4, -160.0));
                    }
                }
                let (a, c) = if dir > 0.0 { (nose.x - 60.0, nose.x + 14.0) } else { (nose.x - 14.0, nose.x + 60.0) };
                self.mangle(vec2(a, g - 100.0), vec2(c, g + 4.0), vec2(v * 1.5, -200.0), 360.0, true);
                self.shunt(vec2(a, g - 100.0), vec2(c, g + 2.0), vec2(v * 1.6, -300.0), 200.0, true);
                if self.hit_rivals(vec2(a, g - 110.0), vec2(c, g + 4.0), 560.0, vec2(v * 2.4, -380.0)) {
                    self.bigs[i].vel.x *= 0.8;
                }
                if self.tick % 9 == 0 {
                    self.cues.push(Cue::Rumble(nose, 0.7));
                    let d = (self.cam.x - nose.x).abs();
                    self.shake((0.34 - d / 3000.0).max(0.02));
                }
                if self.bigs[i].phase == BPhase::Live {
                    let left = (nose.x - self.bigs[i].goal_x) * -dir;
                    if left < 260.0 {
                        self.bigs[i].vel.x *= 1.0 - dt * 1.1;
                    }
                    if left <= 0.0 || self.bigs[i].vel.x.abs() < 14.0 {
                        self.settle_ship(i, false);
                    }
                }
            }
            _ => {}
        }
    }

    fn settle_ship(&mut self, i: usize, held: bool) {
        let b = &mut self.bigs[i];
        let at = b.pos;
        let variant = b.variant;
        b.phase = BPhase::Wreck;
        b.t = 0.0;
        self.count("ship", 1.0);
        self.style.add_bonus(400.0);
        self.thud(at, 1.0);
        self.cues.push(Cue::Creak(at));
        if held {
            self.impact(at - vec2(0.0, 30.0), 0.11);
            self.slowmo = self.slowmo.max(0.8);
            self.slow_k = 0.3;
            self.bonus_text(at - vec2(0.0, 90.0), "FORTY THOUSAND TONNES", 0xffd060);
        }
        if variant == 1 {
            self.throw_people(at - vec2(0.0, 70.0), 16, vec2(-420.0, -200.0), 200.0);
        }
        for k in 0..3 {
            self.booms.push((at + vec2(60.0 + 110.0 * k as f32, -60.0), 20.0, 160.0, 0.4 + 0.4 * k as f32));
        }
        self.news.push(if variant == 1 { "LAST FERRY 'RETURNED TO PORT'. NO REFUNDS" } else { "CONTAINER SHIP ENTERS TOWN CENTRE. PARKING RESTRICTIONS APPLY" }.into());
    }

    fn step_doom(&mut self, i: usize, dt: f32) {
        let b = &self.bigs[i];
        let bi = b.variant as usize;
        let (t, end) = (b.t, b.max_hp);
        let Some(bd) = self.world.buildings.get(bi).cloned() else {
            self.bigs[i].phase = BPhase::Gone;
            return;
        };
        let (x0, x1) = (bd.x0 as f32, bd.x1 as f32);
        let inside = self.player.m.pos.x > x0 - 6.0 && self.player.m.pos.x < x1 + 6.0;
        self.prompt = Some((format!("{:.0}", (end - t).max(0.0).ceil()), (t / end).min(1.0)));
        self.trauma = self.trauma.max((0.08 + 0.22 * t / end) * if inside { 1.0 } else { 0.4 });
        let tall = (bd.ground - bd.top) as f32;
        // Charges going, floor by floor.
        if (t / 1.5) as i32 != ((t - dt) / 1.5) as i32 && t < end - 0.5 {
            let at = vec2(self.rng.range(x0 + 12.0, x1 - 12.0), bd.ground as f32 - self.rng.range(20.0, tall * 0.9));
            self.explode(at, 14.0, 110.0, false);
        }
        if t >= end {
            // The feet go.
            let mut x = x0 + 6.0;
            while x < x1 {
                self.world.blast(x, bd.ground as f32 - 16.0, 15.0, 700.0, vec2(0.0, -120.0));
                self.world.blast(x, bd.ground as f32 - 36.0, 13.0, 700.0, vec2(0.0, -120.0));
                x += 12.0;
            }
            self.flash = 0.5;
            self.shake(1.0);
            self.slowmo = self.slowmo.max(1.0);
            self.slow_k = 0.35;
            self.cues.push(Cue::Explosion(vec2((x0 + x1) * 0.5, bd.ground as f32), 1.0));
            self.bigs[i].phase = BPhase::Gone;
            if inside {
                self.player.hurt(60.0, vec2(0.0, 300.0));
                self.bonus_text(self.player.head(), "UNDER IT", 0xff5040);
            } else {
                self.style.add_bonus(200.0);
                self.bonus_text(self.player.head() - vec2(0.0, 12.0), "CLEAR", 0x60e0d0);
            }
            self.count("escaped", 1.0);
        }
    }

    fn step_racer(&mut self, i: usize, dt: f32) {
        let g = self.ground();
        let you = self.player.m.pos;
        let b = &mut self.bigs[i];
        if b.cool > 0.0 || self.cut.is_some() {
            self.prompt = Some(("ON YOUR MARKS".into(), -1.0));
            return;
        }
        // He runs as fast as he needs to, and no faster. He wants you to see his back.
        let lead = (b.pos.x - you.x) * b.dir;
        let speed = (395.0 - lead * 0.45).clamp(250.0, 560.0);
        b.vel.x = b.dir * speed;
        b.pos.x += b.vel.x * dt;
        b.pos.y = self.world.surface_below(b.pos.x as i32, g as i32 - 60, 80).unwrap_or(g as i32) as f32;
        b.ang += dt * speed * 0.09;
        let (x, dir, goal) = (b.pos.x, b.dir, b.goal_x);
        let left = (goal - you.x) * dir;
        self.prompt = Some((if lead > 0.0 { format!("BEHIND BY {:.0}", lead * 0.055) } else { format!("AHEAD BY {:.0}", -lead * 0.055) }, (1.0 - left / 2600.0).clamp(0.0, 1.0)));
        if self.tick % 4 == 0 {
            self.world.parts_push(Particle { x, y: g - 12.0, vx: -dir * 60.0, vy: -20.0, col: 0xf0e040, kind: PK::Spark, mat: AIR, life: 0.4, size: 1 });
        }
        if left <= 0.0 {
            self.bigs[i].phase = BPhase::Gone;
            self.count("race", 1.0);
            self.cues.push(Cue::QteGood);
            self.bonus_text(self.player.head() - vec2(0.0, 14.0), "FIRST", 0xf0e040);
        } else if (goal - x) * dir <= 0.0 {
            // Beaten: he turns round and does it again.
            let far = (if dir < 0.0 { self.road.1 - 200.0 } else { self.road.0 + 200.0 } - you.x).abs();
            let b = &mut self.bigs[i];
            b.dir = -dir;
            b.pos.x = you.x - dir * 30.0;
            b.goal_x = you.x - dir * far.min(2600.0);
            b.cool = 1.0;
            self.say("BLITZ", "Again? Go on then. Other way this time. I'll walk the first bit.");
            self.cues.push(Cue::QteBad);
        }
    }

    // ------------------------------------------------------------ on air

    fn step_live(&mut self, dt: f32) {
        let Some(mut l) = self.live else { return };
        if l.lost > 0.0 {
            l.lost -= dt;
            l.viewers *= 1.0 - dt * 0.05;
        } else if !self.bigs.iter().any(|b| b.kind == BigK::Drone && b.alive()) {
            let at = self.player.chest() - vec2(self.player.facing * 260.0, 170.0);
            let i = self.big(BigK::Drone, at, 1.0);
            self.bigs[i].hp = 8.0;
            self.bigs[i].max_hp = 8.0;
        }
        // They came to watch something: whatever pays style brings them in, and it wears off.
        let made = (self.style.total - l.last_total).max(0.0);
        l.last_total = self.style.total;
        if l.lost <= 0.0 && made > 0.0 {
            l.viewers += made * 0.0011 * (1.0 + 0.25 * self.style.rank() as f32);
            l.dull = 0.0;
        } else {
            l.dull += dt;
            if l.dull > 3.0 {
                l.viewers = (l.viewers - dt * 0.05).max(0.2);
            }
        }
        l.peak = l.peak.max(l.viewers);
        self.tallies.insert("viewers", l.viewers);
        self.live = Some(l);
    }

    fn step_drone(&mut self, i: usize, dt: f32) {
        let you = self.player.chest();
        let b = &mut self.bigs[i];
        let side = if b.pos.x < you.x { -1.0 } else { 1.0 };
        let want = vec2(you.x + side * 105.0, (you.y - 95.0 + (b.t * 1.3).sin() * 8.0).max(40.0));
        let v = (want - b.pos) * 2.2;
        b.vel += (v - b.vel) * (dt * 3.0).min(1.0);
        b.pos += b.vel * dt;
        b.dir = -side;
        b.ang = (b.vel.x / 900.0).clamp(-0.3, 0.3);
    }

    // ------------------------------------------------------------ duels

    fn step_duel(&mut self, inp: &Input, dt: f32) {
        let Some(mut d) = self.duel else { return };
        if self.cut.is_some() {
            // Let the camera have its look first.
            return;
        }
        if d.ri >= self.rivals.len() || !self.rivals[d.ri].fighting() || !self.player.alive() {
            self.duel = None;
            self.let_go();
            return;
        }
        let g = self.ground();
        d.t += dt;
        d.blow += dt;
        self.player.state = PState::Clash;
        self.player.m.vel = Vec2::ZERO;
        self.player.flying = false;
        self.rivals[d.ri].m.vel = Vec2::ZERO;
        self.rivals[d.ri].state = RState::Recover { t: 0.6 };
        let mashed = self.mash(inp);
        match d.kind {
            DuelK::Drag => {
                d.k -= dt * 0.18;
                if mashed {
                    d.k += 0.085;
                    d.hits += 1;
                    d.blow = 0.0;
                }
                let speed = 820.0;
                let x = self.player.m.pos.x + d.dir * speed * dt;
                if x < self.road.0 + 80.0 || x > self.road.1 - 80.0 {
                    d.dir = -d.dir;
                }
                let y = self.player.m.pos.y + (g - 26.0 - 40.0 * (d.t * 2.2).sin().abs() - self.player.m.pos.y) * (dt * 5.0).min(1.0);
                let lead_x = if d.lead { 13.0 } else { -13.0 };
                self.player.m.pos = vec2(x, y);
                self.player.facing = if d.lead { d.dir } else { -d.dir };
                let r = &mut self.rivals[d.ri];
                r.m.pos = vec2(x + d.dir * lead_x, y);
                r.facing = if d.lead { -d.dir } else { d.dir };
                // Whoever's in front goes through everything first.
                let nose = vec2(x + d.dir * 22.0, y - 20.0);
                let n = self.plough(nose, 25.0, 420.0, vec2(d.dir * 600.0, -120.0));
                if n > 0 && self.tick % 3 == 0 {
                    self.cues.push(Cue::Smash(nose, 1.0));
                    self.shake(0.3);
                    let front = if d.lead { self.rivals[d.ri].chest() } else { self.player.chest() };
                    self.world.spray_blood(front, vec2(-d.dir, -0.3), 4, 160.0);
                }
                self.mangle(nose - vec2(26.0, 30.0), nose + vec2(26.0, 30.0), vec2(d.dir * 900.0, -300.0), 260.0, d.lead);
                self.shunt(nose - vec2(20.0, 20.0), nose + vec2(20.0, 30.0), vec2(d.dir * 700.0, -400.0), 200.0, true);
                self.trauma = self.trauma.max(0.4);
                self.prompt = Some((if d.lead { "THROUGH IT" } else { "TURN HIM ROUND" }.into(), if d.lead { 1.0 } else { d.k }));
                if !d.lead && d.k >= 1.0 {
                    d.lead = true;
                    d.lead_t = 0.0;
                    d.dir = -d.dir;
                    self.impact(self.player.chest(), 0.1);
                    self.cues.push(Cue::SuperHit(self.player.chest()));
                    self.bonus_text(self.player.head() - vec2(0.0, 20.0), "YOUR TURN", 0x60e0d0);
                }
                if d.lead {
                    d.lead_t += dt;
                }
                let lost = !d.lead && (d.k <= 0.0 || d.t > 6.0);
                if lost || d.lead && d.lead_t > 1.5 {
                    let at = self.player.m.pos;
                    self.end_duel();
                    if d.lead {
                        let r = &mut self.rivals[d.ri];
                        r.hp = (r.hp - r.max_hp * 0.12).max(r.max_hp * 0.06);
                        r.stagger = 2.5;
                        r.state = RState::Knocked { t: 1.2 };
                        r.m.vel = vec2(d.dir * 900.0, -200.0);
                        self.style.add_bonus(300.0);
                    } else {
                        self.player.iframes = 0.0;
                        self.player.hurt(30.0, vec2(d.dir * 900.0, -200.0));
                        self.rivals[d.ri].state = RState::Recover { t: 0.8 };
                    }
                    self.world.blast(at.x + d.dir * 30.0, at.y - 16.0, 34.0, 420.0, vec2(d.dir * 500.0, -100.0));
                    self.thud(at, 1.0);
                    self.impact(at, 0.09);
                    self.count("duel", 1.0);
                    return;
                }
            }
            DuelK::Orbit => {
                if mashed && d.t > ORBIT_UP && d.t < ORBIT_FALL && d.blow > 0.07 {
                    d.hits += 1;
                    d.blow = 0.0;
                    self.cues.push(Cue::PunchHeavy(self.player.chest()));
                    self.shake(0.35);
                    if d.hits % 4 == 0 {
                        self.hitstop = self.hitstop.max(0.05);
                    }
                }
                let won = d.hits >= ORBIT_HITS;
                if won && d.t < ORBIT_FALL - 0.2 {
                    d.lead = true;
                    d.t = ORBIT_FALL - 0.2;
                    self.cues.push(Cue::Boom(self.player.chest()));
                    self.flash = 0.6;
                }
                self.prompt = Some((if d.t < ORBIT_UP { "UP".into() } else if d.t < ORBIT_FALL { "BEAT HIM DOWN".to_string() } else { "HOLD ON".into() }, (d.hits as f32 / ORBIT_HITS as f32).min(1.0)));
                if d.t >= ORBIT_FALL {
                    self.trauma = self.trauma.max(0.5);
                }
                if d.t >= ORBIT_LAND {
                    // Down, from the edge of the air.
                    self.end_duel();
                    let x = self.player.m.pos.x.clamp(self.road.0 + 200.0, self.road.1 - 200.0);
                    let at = vec2(x, g);
                    self.world.blast(x, g - 4.0, 62.0, 520.0, vec2(0.0, 300.0));
                    self.explode(at - vec2(0.0, 10.0), 40.0, 300.0, true);
                    for k in 1..7 {
                        for s in [-1.0f32, 1.0] {
                            // Every window for a quarter of a mile.
                            self.world.blast(x + s * 90.0 * k as f32, g - 90.0, 80.0, 14.0, vec2(s * 200.0, 0.0));
                        }
                    }
                    self.mangle(at - vec2(260.0, 200.0), at + vec2(260.0, 40.0), vec2(0.0, -900.0), 170.0, true);
                    self.shunt(at - vec2(300.0, 90.0), at + vec2(300.0, 10.0), vec2(0.0, -620.0), 120.0, true);
                    self.fx.push(Fx::Ring { at, r: 10.0, max: 520.0, t: 0.8, col: 0xffe0c0 });
                    self.boom_fx = 0.6;
                    self.boom_at = at;
                    self.player.m.pos = vec2(x - 16.0, g - 2.0);
                    if let Some(p) = self.player.m.free_spot(&self.world) {
                        self.player.m.pos = p;
                    }
                    self.player.iframes = 2.0;
                    self.player.bloody = 1.0;
                    let r = &mut self.rivals[d.ri];
                    r.m.pos = self.player.m.pos + vec2(30.0, 0.0);
                    if let Some(p) = r.m.free_spot(&self.world) {
                        r.m.pos = p;
                    }
                    r.hp = (r.max_hp * if d.lead { 0.1 } else { 0.24 }).min(r.hp);
                    r.stagger = 3.5;
                    r.state = RState::Knocked { t: 1.6 };
                    self.flash = 1.0;
                    self.shake(1.0);
                    self.impact(at, 0.14);
                    self.slowmo = 1.2;
                    self.slow_k = 0.25;
                    self.cues.push(Cue::Explosion(at, 1.0));
                    self.cues.push(Cue::SuperHit(at));
                    self.count("orbit", 1.0);
                    return;
                }
            }
        }
        self.duel = Some(d);
    }

    fn end_duel(&mut self) {
        self.duel = None;
        self.let_go();
        self.player.iframes = self.player.iframes.max(0.6);
        if let Some(p) = self.player.m.free_spot(&self.world) {
            self.player.m.pos = p;
        }
    }
}

/// A slab's size: a church spire's top, a shipping container, a relay module.
pub fn slab_size(variant: u8) -> (f32, f32) {
    match variant {
        1 => (74.0, 28.0),
        2 => (80.0, 30.0),
        _ => (64.0, 40.0),
    }
}
