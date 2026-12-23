//! Things to pick up and hit people with. Eight are found (and two are what's left when one of
//! those breaks), and each does something the others don't. They lie about where they'd be, the
//! right button takes one, and they wear out, get thrown, and stick in whatever they land in.
//! The hunting sense is in `hunt.rs`, the sandbox's instruments in `lab.rs`.

use super::body::*;
use super::game::{Fx, Game, ProjK};
use super::gen::{District, Style};
use super::mat::*;
use super::people::{limb_bit, How, Role};
use super::player::{Held, Input, Strike, SK, SWING_T};
use super::vehicles::VState;
use super::world::{Particle, PK};
use super::Cue;
use crate::rng::hash2;
use crate::DT;
use macroquad::math::{vec2, Vec2};

pub const TIP_SENSE: u32 = 20;
pub const TIP_ARM: u32 = 21;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ArmK {
    /// Takes off whatever it meets.
    Axe,
    /// Two good hits, then it's a stake.
    Stool,
    Stake,
    /// One hit, then it's a broken bottle.
    Bottle,
    Shard,
    /// Swung flat it clears a row; thrown flat it goes through one.
    Sign,
    /// Walls and kneecaps.
    Sledge,
    /// Reels people in.
    Chain,
    /// Throw it.
    Gas,
    /// Hold the button down.
    Saw,
}

impl ArmK {
    /// The found ones: the sandbox's rack, in order.
    pub const RACK: [ArmK; 8] = [ArmK::Axe, ArmK::Sledge, ArmK::Sign, ArmK::Stool, ArmK::Bottle, ArmK::Chain, ArmK::Gas, ArmK::Saw];

    pub fn name(self) -> &'static str {
        match self {
            ArmK::Axe => "FIRE AXE",
            ArmK::Stool => "PUB STOOL",
            ArmK::Stake => "STAKE",
            ArmK::Bottle => "BOTTLE",
            ArmK::Shard => "BROKEN BOTTLE",
            ArmK::Sign => "ROAD SIGN",
            ArmK::Sledge => "SLEDGEHAMMER",
            ArmK::Chain => "HOOK AND CHAIN",
            ArmK::Gas => "GAS BOTTLE",
            ArmK::Saw => "DISC CUTTER",
        }
    }

    /// What it says it does, for the HUD: (left button, right button, slam).
    pub fn uses(self) -> (&'static str, &'static str, &'static str) {
        match self {
            ArmK::Axe => ("take off what you aim at", "throw it: it stays in them", "split them"),
            ArmK::Stool => ("swing (two, then it's a stake)", "throw", "smash down"),
            ArmK::Stake => ("stab", "throw: pins them to the wall", "smash down"),
            ArmK::Bottle => ("break it on someone", "throw: glass everywhere", "smash down"),
            ArmK::Shard => ("stab: they bleed out", "throw", "smash down"),
            ArmK::Sign => ("clear a row", "throw flat: it goes through a row", "smash down"),
            ArmK::Sledge => ("kneecaps, walls", "throw", "bring the floor down"),
            ArmK::Chain => ("hook where you aim, reel in", "throw: ties them to the nearest thing", "whirl it"),
            ArmK::Gas => ("swing it (three, if you must)", "throw, and stand back", "set it off here"),
            ArmK::Saw => ("hold: cut", "throw it running", "smash down"),
        }
    }

    /// Uses in a fresh one (the disc cutter's are fifths of a tenth of a second of fuel).
    pub fn wear(self) -> u8 {
        match self {
            ArmK::Axe => 9,
            ArmK::Stool => 2,
            ArmK::Stake => 3,
            ArmK::Bottle => 1,
            ArmK::Shard => 6,
            ArmK::Sign => 8,
            ArmK::Sledge => 12,
            ArmK::Chain => 10,
            ArmK::Gas => 3,
            ArmK::Saw => 100,
        }
    }

    /// Thrust rather than swung.
    pub fn thrust(self) -> bool {
        matches!(self, ArmK::Stake | ArmK::Shard)
    }

    /// From the hand to the far end, in cells.
    pub fn len(self) -> f32 {
        match self {
            ArmK::Axe => 21.0,
            ArmK::Stool => 13.0,
            ArmK::Stake => 14.0,
            ArmK::Bottle | ArmK::Shard => 8.0,
            ArmK::Sign => 28.0,
            ArmK::Sledge => 23.0,
            ArmK::Chain => 14.0,
            ArmK::Gas => 13.0,
            ArmK::Saw => 19.0,
        }
    }
}

/// How long a swing of what you're holding takes.
pub fn swing_dur(h: Held) -> f32 {
    match h {
        Held::Arm { kind: ArmK::Sledge, .. } => 0.5,
        Held::Arm { kind: ArmK::Axe, .. } => 0.34,
        Held::Arm { kind: ArmK::Sign, .. } => 0.4,
        Held::Arm { kind: ArmK::Shard, .. } => 0.2,
        Held::Arm { kind: ArmK::Stake, .. } => 0.26,
        _ => SWING_T,
    }
}

/// What a weapon's lodged in.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lodged {
    No,
    Wall,
    /// In someone, at this point of their body.
    Body { id: u32, point: usize },
}

/// A weapon out of anyone's hands: lying there, in the air, or stuck in something.
#[derive(Clone, Debug)]
pub struct Loose {
    pub kind: ArmK,
    pub hp: u8,
    /// Its middle.
    pub pos: Vec2,
    pub vel: Vec2,
    pub ang: f32,
    pub av: f32,
    /// Seconds left as something thrown (0: just lying about).
    pub fly: f32,
    pub lodged: Lodged,
    /// Who it's already been through.
    hit: Vec<u32>,
    /// Marks whoever's skewered on it.
    tag: u32,
    rest: bool,
}

impl Loose {
    pub fn lying(kind: ArmK, hp: u8, pos: Vec2) -> Loose {
        Loose { kind, hp, pos, vel: Vec2::ZERO, ang: 0.0, av: 0.0, fly: 0.0, lodged: Lodged::No, hit: Vec::new(), tag: 0, rest: false }
    }

    /// Left standing where it is.
    pub fn stand(&mut self) {
        self.rest = true;
    }
}

/// The far end of the chain, once it's let go.
#[derive(Clone, Copy, Debug)]
pub struct Hook {
    pub pos: Vec2,
    pub vel: Vec2,
    pub t: f32,
    pub back: bool,
    pub who: Option<u32>,
}

/// A traffic cone.
#[derive(Clone, Copy, Debug)]
pub struct Cone {
    pub pos: Vec2,
    pub vel: Vec2,
    pub ang: f32,
    av: f32,
}

/// The arsenal's own dice, so that what it rolls doesn't change what the rest of the town does.
#[derive(Clone)]
pub struct Dice(pub crate::rng::Rng);

impl Default for Dice {
    fn default() -> Self {
        Dice(crate::rng::Rng::new(0xA25E))
    }
}

/// State for one descent (`Game::arsenal`).
#[derive(Clone, Default)]
pub struct Arsenal {
    pub loose: Vec<Loose>,
    pub cones: Vec<Cone>,
    /// Where a fire point was: the red box an axe came out of.
    pub boxes: Vec<Vec2>,
    /// Civilians with something in their hand.
    pub carry: Vec<(u32, ArmK)>,
    pub hook: Option<Hook>,
    /// The cutter's running.
    pub sawing: bool,
    /// Blasts this tick, for what they set off (`Game::explode` fills it).
    pub blasts: Vec<(Vec2, f32)>,
    placed: bool,
    pub(crate) dice: Dice,
    /// What was in your hand a moment ago, so that being knocked flat drops it.
    was: Option<(ArmK, u8)>,
    tags: u32,
    pub sense: super::hunt::Sense,
    pub lab: super::lab::Lab,
}

impl Arsenal {
    /// How fast the world runs: the hunting sense slows it.
    pub fn time_k(&self) -> f32 {
        self.sense.time_k()
    }
}

/// What you're holding points this way: at rest up and forward, or round (or out) in a swing.
pub fn arm_dir(pl: &super::player::Player) -> Vec2 {
    let f = pl.facing;
    let Held::Arm { kind, .. } = pl.held else { return vec2(f, -0.2) };
    let rest = match kind {
        ArmK::Saw | ArmK::Shard | ArmK::Bottle => pl.aim,
        ArmK::Stake => (pl.aim + vec2(0.0, -0.2)).normalize_or(vec2(f, 0.0)),
        ArmK::Chain => vec2(f * 0.35, 0.94),
        ArmK::Sledge => vec2(-f * 0.45, -0.9),
        _ => vec2(f * 0.45, -0.9),
    };
    if pl.swing_t <= 0.0 {
        return rest;
    }
    let k = 1.0 - pl.swing_t / swing_dur(pl.held);
    if kind.thrust() || kind == ArmK::Chain {
        return pl.aim;
    }
    let e = 1.0 - (1.0 - k) * (1.0 - k);
    if kind == ArmK::Sign {
        // Flat round, from behind you.
        let a = -1.9 + 3.6 * e;
        return vec2(a.sin() * f, -a.cos() * 0.35);
    }
    let a = -0.7 + 3.0 * e;
    vec2(a.sin() * f, -a.cos())
}

/// How far out the hand is: a thrust goes out and comes back.
pub fn arm_reach(pl: &super::player::Player) -> f32 {
    let Held::Arm { kind, .. } = pl.held else { return 6.0 };
    if pl.swing_t > 0.0 && kind.thrust() {
        let k = 1.0 - pl.swing_t / swing_dur(pl.held);
        return 4.0 + 14.0 * (k * std::f32::consts::PI).sin();
    }
    7.0
}

impl Game {
    /// Once a tick, after the vehicles and before the world. `dt` is world time (slowed by QTEs).
    pub(crate) fn step_arsenal(&mut self, inp: &Input, dt: f32) {
        if !self.arsenal.placed {
            self.arsenal.placed = true;
            self.place_arms();
        }
        self.keep_hold(inp);
        self.step_saw(inp, dt);
        self.step_hook(dt);
        self.step_loose(dt);
        self.step_cones(dt);
        self.step_carried();
        self.arsenal.blasts.clear();
        self.step_sense();
        self.step_lab(dt);
        if self.tick % 20 == 0 && self.player.held == Held::None && !self.player.disguised && self.tips & (1 << TIP_ARM) == 0 {
            if let Some(i) = self.arm_in_reach() {
                let s = format!("A {}. Right click picks it up. Break it on something you don't need.", self.arsenal.loose[i].kind.name().to_lowercase());
                self.tip(TIP_ARM, &s);
            }
        }
    }

    // ------------------------------------------------------------- where they are

    fn place_arms(&mut self) {
        let you = self.player.m.pos;
        let mut out: Vec<Loose> = Vec::new();
        let mut lay = |g: &Game, k: ArmK, x: f32, y: f32| {
            let fy = g.floor_below(vec2(x, y));
            if !g.world.walk_blocked(x as i32, fy as i32 - 3) {
                let mut l = Loose::lying(k, k.wear(), vec2(x, fy - 2.0));
                l.ang = if matches!(k, ArmK::Stool | ArmK::Gas | ArmK::Bottle | ArmK::Sign) { -std::f32::consts::FRAC_PI_2 } else { -0.08 };
                if matches!(k, ArmK::Stool | ArmK::Gas | ArmK::Bottle | ArmK::Sign) {
                    l.pos.y = fy - k.len() * 0.5;
                }
                l.rest = true;
                out.push(l);
            }
        };
        let mut boxes = Vec::new();
        for b in self.world.buildings.iter() {
            let h = b.seed;
            let w = (b.x1 - b.x0) as f32;
            let at = |k: f32| b.x0 as f32 + 10.0 + (w - 20.0) * k;
            let y = b.ground as f32 - 12.0;
            // Whatever the building's made of, some rooms have a use.
            let tools: &[(ArmK, f32)] = if b.name.contains("LAUNDRY") {
                &[(ArmK::Sledge, 0.2), (ArmK::Chain, 0.35), (ArmK::Saw, 0.6), (ArmK::Gas, 0.8)]
            } else if b.name.contains("CANTEEN") {
                &[(ArmK::Stool, 0.2), (ArmK::Stool, 0.5), (ArmK::Bottle, 0.35), (ArmK::Gas, 0.9)]
            } else if b.name.contains(" WING") {
                &[(ArmK::Stool, 0.3), (ArmK::Stool, 0.7)]
            } else {
                &[]
            };
            for (k, u) in tools {
                lay(self, *k, at(*u), y);
            }
            match Style::from_u8(b.style) {
                Style::Pub => {
                    lay(self, ArmK::Stool, at(0.3), y);
                    lay(self, ArmK::Stool, at(0.62), y);
                    lay(self, ArmK::Bottle, at(0.45), y);
                    // The smokers' end.
                    lay(self, ArmK::Stool, b.x0 as f32 - 12.0, y);
                    lay(self, ArmK::Bottle, b.x1 as f32 + 9.0, y);
                }
                Style::Shop => match h % 3 {
                    0 => lay(self, ArmK::Bottle, at(0.4), y),
                    1 => lay(self, ArmK::Gas, b.x1 as f32 + 10.0, y),
                    _ => {}
                },
                Style::Warehouse => {
                    lay(self, [ArmK::Sledge, ArmK::Chain][(h % 2) as usize], at(0.25), y);
                    lay(self, [ArmK::Gas, ArmK::Saw][(h / 2 % 2) as usize], at(0.7), y);
                    lay(self, ArmK::Chain, b.x0 as f32 - 14.0, y);
                }
                Style::Office | Style::Dep | Style::Tower | Style::Module => {
                    let x = at(0.2);
                    lay(self, ArmK::Axe, x, y);
                    boxes.push(vec2(x, b.ground as f32 - 20.0));
                    if Style::from_u8(b.style) == Style::Module {
                        lay(self, [ArmK::Saw, ArmK::Chain][(h % 2) as usize], at(0.75), y);
                    }
                }
                Style::Terrace if h % 4 == 0 => lay(self, [ArmK::Bottle, ArmK::Sledge, ArmK::Axe][(h / 4 % 3) as usize], at(0.5), y),
                _ => {}
            }
        }
        // Roadworks: a sign, some cones, and the tools somebody left for the night. The first is a
        // short walk from where you land.
        if !self.district.off_world() {
            let gy = self.ground();
            let (r0, r1) = self.road;
            let mut x = you.x + 230.0;
            while x > r0 + 200.0 {
                x -= 1150.0;
            }
            while x < r1 - 120.0 {
                let clear = |x: f32| self.world.walk_blocked(x as i32, gy as i32) && (1..36).all(|d| !self.world.walk_blocked(x as i32, gy as i32 - d));
                if x > r0 + 60.0 && (x - you.x).abs() > 150.0 && [-20.0, 0.0, 22.0, 44.0].iter().all(|d| clear(x + d)) {
                    let h = hash2(x as i32, 5, 71);
                    lay(self, ArmK::Sign, x, gy - 8.0);
                    let tool = match self.district {
                        District::Works => ArmK::Gas,
                        _ => [ArmK::Sledge, ArmK::Saw, ArmK::Gas][(h % 3) as usize],
                    };
                    lay(self, tool, x + 30.0, gy - 8.0);
                    for d in [-14.0, 14.0, 46.0] {
                        self.arsenal.cones.push(Cone { pos: vec2(x + d, gy), vel: Vec2::ZERO, ang: 0.0, av: 0.0 });
                    }
                }
                x += 1150.0 + (hash2(x as i32, 9, 13) % 260) as f32;
            }
        }
        out.retain(|l| (l.pos.x - you.x).abs() > 60.0);
        self.arsenal.loose.append(&mut out);
        self.arsenal.boxes = boxes;
        // A few people have something in their hand already.
        let mut n = 0;
        for p in self.people.list.iter().filter(|p| p.role == Role::Civ && (!p.indoors || p.kit == 1)) {
            // (An inmate's is a chair leg, sharpened.)
            if n < 14 && hash2(p.id as i32, 3, 41) % if p.kit == 1 { 5 } else { 11 } == 0 {
                let k = if p.kit == 1 { ArmK::Stake } else if hash2(p.id as i32, 8, 2) % 5 == 0 { ArmK::Chain } else { ArmK::Bottle };
                self.arsenal.carry.push((p.id, k));
                n += 1;
            }
        }
    }

    /// Whoever had something in their hand drops it when they go down.
    fn step_carried(&mut self) {
        if self.tick % 4 != 0 || self.arsenal.carry.is_empty() {
            return;
        }
        let mut dropped = Vec::new();
        let list = &self.people.list;
        self.arsenal.carry.retain(|(id, k)| match list.iter().find(|p| p.id == *id) {
            Some(p) if p.standing() => true,
            Some(p) => {
                dropped.push((*k, p.body.p[RHAND]));
                false
            }
            None => false,
        });
        for (k, at) in dropped {
            let v = vec2(self.arsenal.dice.0.sym() * 90.0, -170.0);
            self.drop_arm(k, k.wear(), at, v);
        }
    }

    pub(crate) fn drop_arm(&mut self, kind: ArmK, hp: u8, at: Vec2, vel: Vec2) {
        let mut l = Loose::lying(kind, hp, at);
        l.vel = vel;
        l.av = self.arsenal.dice.0.sym() * 9.0;
        l.ang = self.arsenal.dice.0.sym() * 3.0;
        if self.arsenal.loose.len() > 90 {
            self.arsenal.loose.remove(0);
        }
        self.arsenal.loose.push(l);
    }

    // ------------------------------------------------------------- picking up

    /// Where a loose weapon can be taken hold of.
    fn handle(&self, l: &Loose) -> Vec2 {
        l.pos
    }

    /// The nearest weapon you could just pick up.
    pub fn arm_in_reach(&self) -> Option<usize> {
        let (c, hand, feet) = (self.player.chest(), self.player.hand(), self.player.m.pos - vec2(0.0, 4.0));
        let d = |l: &Loose| {
            let p = self.handle(l);
            (p - c).length().min((p - hand).length()).min((p - feet).length())
        };
        self.arsenal.loose.iter().enumerate().filter(|(_, l)| l.fly <= 0.0 && d(l) < 28.0).min_by(|a, b| d(a.1).total_cmp(&d(b.1))).map(|(i, _)| i)
    }

    /// The right button's first question: is it a weapon you want? The one under the cursor, or
    /// the one at your feet if there's nobody to grab. A person you're aiming at always wins,
    /// unless it's the handle sticking out of them.
    pub(crate) fn grab_arm(&mut self) -> bool {
        if self.player.held != Held::None {
            return false;
        }
        let (cur, c, hand) = (self.player.aim_pt, self.player.chest(), self.player.hand());
        let near = |p: &super::people::Person| {
            let at = if p.ragdoll { p.body.p[CHEST] } else { p.chest() };
            (at - hand).length().min((at - c).length() + 6.0) < 30.0
        };
        let mut someone = false;
        let mut aimed: Option<(f32, bool)> = None;
        for p in self.people.list.iter().filter(|p| !p.gone && !p.held && near(p)) {
            someone = true;
            let d = (p.body.p[p.body.nearest(cur)] - cur).length();
            if d < 9.0 && aimed.map(|a| d < a.0).unwrap_or(true) {
                aimed = Some((d, p.alive));
            }
        }
        let under = self.arsenal.loose.iter().enumerate().filter(|(_, l)| l.fly <= 0.0 && (self.handle(l) - c).length() < 48.0).map(|(i, l)| (i, (self.handle(l) - cur).length().min((l.pos + Vec2::from_angle(l.ang) * l.kind.len() * 0.4 - cur).length()))).filter(|(_, d)| *d < 9.0).min_by(|a, b| a.1.total_cmp(&b.1));
        let pick = match (under, aimed) {
            (Some((i, _)), None) => Some(i),
            (Some((i, _)), Some((_, alive))) if !alive && matches!(self.arsenal.loose[i].lodged, Lodged::Body { .. }) => Some(i),
            (_, Some(_)) => None,
            (None, None) if someone => None,
            (None, None) if self.vehicles.list.iter().any(|v| !v.gone && v.contains(cur, 2.0) && v.contains(hand, 10.0)) => None,
            _ => self.arm_in_reach(),
        };
        let Some(i) = pick else { return false };
        self.take_arm(i);
        true
    }

    fn take_arm(&mut self, i: usize) {
        let l = self.arsenal.loose.remove(i);
        self.player.held = Held::Arm { kind: l.kind, hp: l.hp };
        self.player.swing_t = 0.0;
        self.arsenal.was = Some((l.kind, l.hp));
        let at = self.player.head() - vec2(0.0, 12.0);
        if let Lodged::Body { id, point } = l.lodged {
            // Out it comes.
            if let Some(k) = self.people.list.iter().position(|p| p.id == id) {
                let p = &mut self.people.list[k];
                p.bleed = p.bleed.max(9.0);
                let q = p.body.p[point.min(p.body.p.len() - 1)];
                let d = (self.player.chest() - q).normalize_or(vec2(0.0, -1.0));
                p.body.push(q, d * 160.0, 10.0);
                self.world.spray_blood(q, d, 26, 240.0);
                self.cues.push(Cue::Sever(q));
            }
        }
        self.bonus_text(at, l.kind.name(), 0xd0d0c0);
        self.cues.push(if matches!(l.kind, ArmK::Bottle | ArmK::Stool | ArmK::Stake | ArmK::Shard) { Cue::Whoosh(at) } else { Cue::CarHit(at) });
    }

    /// Being knocked down, grabbing a supe or the drop key all leave it on the floor.
    fn keep_hold(&mut self, inp: &Input) {
        if let Held::Arm { .. } = self.player.held {
            if inp.drop_p {
                self.player.held = Held::None;
            }
        }
        match self.player.held {
            Held::Arm { kind, hp } => self.arsenal.was = Some((kind, hp)),
            _ => {
                if let Some((k, hp)) = self.arsenal.was.take() {
                    let (at, v) = (self.player.hand(), vec2(self.player.facing * 60.0, -110.0));
                    self.drop_arm(k, hp, at, v);
                }
            }
        }
    }

    /// Whatever it was has gone out of your hand for good.
    fn spent(&mut self) {
        self.player.held = Held::None;
        // The click that used it up isn't also a punch.
        self.player.punch_buf = 0.0;
        self.arsenal.was = None;
    }

    /// `n` uses gone. False when that was the last of it.
    fn wear_arm(&mut self, n: u8) -> bool {
        let Held::Arm { kind, hp } = self.player.held else { return false };
        if hp > n {
            self.player.held = Held::Arm { kind, hp: hp - n };
            return true;
        }
        let tip = self.player.chest() + self.player.aim * 22.0;
        self.spent();
        match kind {
            ArmK::Stool => {
                // Three legs gone and a good one left.
                self.debris(tip, 0x8a5a34, 14);
                self.cues.push(Cue::Bone(tip));
                self.player.held = Held::Arm { kind: ArmK::Stake, hp: ArmK::Stake.wear() };
                self.bonus_text(tip - vec2(0.0, 18.0), "NOW IT'S A STAKE", 0xe8c890);
            }
            ArmK::Bottle => {
                self.glass(tip, 14);
                self.player.held = Held::Arm { kind: ArmK::Shard, hp: ArmK::Shard.wear() };
            }
            ArmK::Gas => {
                self.explode(tip, 20.0, 260.0, true);
            }
            _ => {
                let col = if kind == ArmK::Shard { 0x9ac0a8 } else { 0x7a7e84 };
                self.debris(tip, col, 12);
                self.cues.push(Cue::Smash(tip, 0.5));
                self.bonus_text(tip - vec2(0.0, 14.0), if kind == ArmK::Saw { "OUT OF PETROL" } else { "BROKEN" }, 0xd0d0c0);
            }
        }
        false
    }

    fn debris(&mut self, at: Vec2, col: u32, n: usize) {
        for _ in 0..n {
            let v = vec2(self.arsenal.dice.0.sym() * 220.0, -self.arsenal.dice.0.f() * 260.0);
            self.world.parts_push(Particle { x: at.x, y: at.y, vx: v.x, vy: v.y, col, kind: PK::Debris, mat: AIR, life: 0.9, size: 1 });
        }
    }

    fn glass(&mut self, at: Vec2, n: usize) {
        for _ in 0..n {
            let v = vec2(self.arsenal.dice.0.sym() * 260.0, -self.arsenal.dice.0.f() * 260.0);
            self.world.parts_push(Particle { x: at.x, y: at.y, vx: v.x, vy: v.y, col: 0xa8d8b8, kind: PK::Glass, mat: AIR, life: 0.9, size: 1 });
        }
        self.cues.push(Cue::Glass(at));
    }

    fn sparks(&mut self, at: Vec2, dir: Vec2, n: usize) {
        for _ in 0..n {
            let v = dir * self.arsenal.dice.0.range(60.0, 260.0) + vec2(self.arsenal.dice.0.sym() * 120.0, self.arsenal.dice.0.sym() * 120.0 - 40.0);
            self.world.parts_push(Particle { x: at.x, y: at.y, vx: v.x, vy: v.y, col: if self.arsenal.dice.0.chance(0.5) { 0xffe0a0 } else { 0xff9a40 }, kind: PK::Spark, mat: AIR, life: 0.16 + self.arsenal.dice.0.f() * 0.2, size: 1 });
        }
    }

    // ------------------------------------------------------------- harm

    /// Hurt someone with a found weapon (or anything of yours) as `how`.
    pub(crate) fn harm(&mut self, i: usize, at: Vec2, imp: Vec2, dmg: f32, how: How) {
        let mut cues = std::mem::take(&mut self.cues);
        self.people.method = how;
        self.people.hurt(i, at, imp, dmg, &mut self.world, &mut cues, true);
        self.people.method = How::Other;
        self.cues = cues;
        self.violence_t = 3.0;
    }

    /// Take off whatever bone `at` is nearest, whole: an arm at the shoulder or the elbow, a leg,
    /// a head. Arms and legs don't kill by themselves; what's left has to bleed.
    pub(crate) fn take_off(&mut self, i: usize, bone: usize, dir: Vec2, how: How) {
        let p = &self.people.list[i];
        if p.gone || bone >= 11 {
            return;
        }
        let (a, c) = p.body.ends[bone];
        let at = p.body.p[a] * 0.5 + p.body.p[c] * 0.5;
        if bone <= 1 {
            let h = self.people.list[i].body.p[HEAD];
            self.harm(i, h, dir * 420.0 - vec2(0.0, 220.0), 78.0, how);
            let p = &mut self.people.list[i];
            if !p.headless && !p.gone {
                p.headless = true;
                p.body.sever(0);
                p.hp = -1.0;
                p.alive = false;
                p.bleed = 8.0;
            }
            return;
        }
        self.harm(i, at, dir * 240.0 - vec2(0.0, 60.0), if bone == 2 { 60.0 } else { 34.0 }, how);
        let p = &mut self.people.list[i];
        if p.gone {
            return;
        }
        let lived = p.alive;
        if p.body.sever(bone) {
            let (k, ch) = p.body.ends[bone];
            let v = dir * 330.0 + vec2(0.0, -240.0);
            p.body.o[ch] = p.body.p[ch] - v * DT;
            p.body.o[k] = p.body.p[k] - v * 0.6 * DT;
            let q = p.body.p[a];
            let force = p.role.is_force();
            if bone == 2 {
                p.hp = -1.0;
                p.alive = false;
            } else if lived {
                self.people.maimed.push((q, force));
            }
            self.world.spray_blood(q, dir, 34, 280.0);
            self.world.spray_blood(q, -dir, 12, 160.0);
            self.cues.push(Cue::Sever(q));
        }
        let p = &mut self.people.list[i];
        p.bleed = p.bleed.max(9.0);
        p.broken |= limb_bit(bone);
    }

    /// People the weapon reaches from `from` along `dir`: nearest first.
    fn in_arc(&self, at: Vec2, r: f32) -> Vec<usize> {
        let mut v: Vec<(usize, f32)> = self
            .people
            .list
            .iter()
            .enumerate()
            .filter(|(_, p)| !p.gone && !p.held)
            .map(|(i, p)| (i, (p.body.p[p.body.nearest(at)] - at).length()))
            .filter(|(i, d)| *d < r && !(d > &10.0 && self.world.raycast(self.player.chest(), self.people.list[*i].chest(), true).is_some()))
            .collect();
        v.sort_by(|a, b| {
            // The living first.
            let k = |x: &(usize, f32)| x.1 + if self.people.list[x.0].alive { 0.0 } else { 30.0 };
            k(a).total_cmp(&k(b))
        });
        v.into_iter().map(|x| x.0).collect()
    }

    /// What the cursor picks out on someone in reach: a point and a bone.
    fn picked(&self, i: usize, reach: f32) -> (Vec2, usize) {
        let c = self.player.chest();
        let tip = c + (self.player.aim_pt - c).clamp_length_max(reach);
        let b = &self.people.list[i].body;
        let bone = b.nearest_bone(tip);
        let (a, ch) = b.ends[bone];
        let (pa, pc) = (b.p[a], b.p[ch]);
        let ab = pc - pa;
        let t = ((tip - pa).dot(ab) / ab.length_squared().max(0.001)).clamp(0.0, 1.0);
        (pa + ab * t, bone)
    }

    /// A point on the trunk, if an arm was only hanging in front of it.
    fn past_the_arm(&self, i: usize, at: Vec2, near: f32) -> Vec2 {
        let b = &self.people.list[i].body;
        if !matches!(b.nearest_bone(at), 7..=10) || seg_dist(at, b.p[NECK], b.p[PELVIS]) > near {
            return at;
        }
        let ab = b.p[PELVIS] - b.p[CHEST];
        let t = ((at - b.p[CHEST]).dot(ab) / ab.length_squared().max(0.001)).clamp(0.3, 0.8);
        let q = b.p[CHEST] + ab * t;
        if matches!(b.nearest_bone(q), 1 | 2) { q } else { (b.p[CHEST] + b.p[NECK]) * 0.5 }
    }

    /// The blow on everything but people.
    fn arm_scenery(&mut self, at: Vec2, r: f32, dmg: f32, imp: f32, cell: (f32, f32)) -> bool {
        let pw = self.player.mods.power;
        let dir = self.player.aim;
        self.resolve(Strike { at, dir, r, cell_r: cell.0, cell_p: cell.1 * pw, dmg: dmg * pw, imp, lift: 120.0, kind: SK::Arm, radial: false })
    }

    /// Left button with a found weapon.
    pub(crate) fn arm_swing(&mut self) {
        let Held::Arm { kind, .. } = self.player.held else { return };
        if self.player.swing_t > 0.0 || kind == ArmK::Saw || self.arsenal.hook.is_some() {
            return;
        }
        if self.player.disguised {
            self.reveal();
        }
        let c = self.player.chest();
        if self.player.aim.x.abs() > 0.05 {
            self.player.facing = self.player.aim.x.signum();
        }
        self.player.swing_t = swing_dur(self.player.held);
        self.player.swing_hit = false;
        self.cues.push(Cue::Whoosh(c));
        if kind == ArmK::Chain {
            self.player.swing_hit = true;
            let from = self.player.hand();
            self.arsenal.hook = Some(Hook { pos: from, vel: self.player.aim * 1300.0, t: 0.0, back: false, who: None });
            self.cues.push(Cue::Net(from));
        }
    }

    /// The swing lands.
    pub(crate) fn arm_strike(&mut self) {
        let Held::Arm { kind, .. } = self.player.held else { return };
        let (c, aim) = (self.player.chest(), self.player.aim);
        let f = self.player.facing;
        let pw = self.player.mods.power;
        let flat = vec2(f, 0.12).normalize();
        let mut hit = false;
        match kind {
            ArmK::Axe => {
                let v = self.in_arc(c + aim * 24.0, 24.0);
                for (n, i) in v.into_iter().take(2).enumerate() {
                    let (at, _) = self.picked(i, 34.0);
                    let at = self.past_the_arm(i, at, 1.6);
                    let bone = self.people.list[i].body.nearest_bone(at);
                    let d = (at - c).normalize_or(aim);
                    if n == 0 {
                        // The trunk's too thick for one: it goes in deep.
                        if bone == 2 || bone == 1 {
                            self.harm(i, at, d * 420.0, 66.0 * pw, How::Chop);
                            let p = &mut self.people.list[i];
                            p.bleed = p.bleed.max(12.0);
                            p.blood -= 25.0;
                            self.cues.push(Cue::Sever(at));
                        } else {
                            self.take_off(i, bone, d, How::Chop);
                        }
                    } else {
                        self.harm(i, at, d * 380.0, 30.0 * pw, How::Chop);
                    }
                    hit = true;
                }
                hit |= self.arm_scenery(c + aim * 26.0, 18.0, 46.0, 600.0, (7.0, 170.0));
            }
            ArmK::Stool | ArmK::Gas => {
                let gas = kind == ArmK::Gas;
                for i in self.in_arc(c + flat * 24.0, 26.0).into_iter().take(2) {
                    let (at, bone) = self.picked(i, 34.0);
                    self.harm(i, at, flat * 900.0 - vec2(0.0, 240.0), if gas { 45.0 } else { 26.0 } * pw, How::Club);
                    let bit = match limb_bit(bone) {
                        0 => 4,
                        b => b,
                    };
                    self.people.list[i].broken |= bit;
                    self.cues.push(Cue::Bone(at));
                    hit = true;
                }
                hit |= self.arm_scenery(c + flat * 26.0, 20.0, 34.0, 800.0, (6.0, 120.0));
            }
            ArmK::Stake | ArmK::Shard => {
                let reach = if kind == ArmK::Stake { 32.0 } else { 27.0 };
                if let Some(i) = self.in_arc(c + aim * (reach - 9.0), 15.0).first().copied() {
                    let (at, _) = self.picked(i, reach);
                    let at = self.past_the_arm(i, at, 9.0);
                    let d = (at - c).normalize_or(aim);
                    let last = matches!(self.player.held, Held::Arm { hp: 1, .. });
                    if kind == ArmK::Stake {
                        self.harm(i, at, d * 150.0, 58.0 * pw, How::Stab);
                        self.people.list[i].bleed = self.people.list[i].bleed.max(10.0);
                    } else {
                        // Hardly a blow at all. They stay on their feet, for a while.
                        self.harm(i, at, d * 90.0, 12.0 * pw, How::Stab);
                        let p = &mut self.people.list[i];
                        p.bleed = p.bleed.max(22.0);
                        p.blood -= 24.0;
                    }
                    self.world.spray_blood(at, -d, 18, 220.0);
                    self.cues.push(Cue::Sever(at));
                    self.stop(0.05);
                    self.shake(0.16);
                    self.kick(d, 4.0);
                    self.player.bloody = (self.player.bloody + 0.08).min(1.0);
                    hit = true;
                    if last && !self.people.list[i].gone {
                        // It stays in them.
                        self.lodge(kind, 1, i, at, d);
                        self.spent();
                        self.incident(at, 1.2);
                        return;
                    }
                } else {
                    hit |= self.arm_scenery(c + aim * reach, 8.0, if kind == ArmK::Stake { 40.0 } else { 18.0 }, 200.0, (2.0, 40.0));
                }
            }
            ArmK::Bottle => {
                if let Some(i) = self.in_arc(c + aim * 18.0, 20.0).first().copied() {
                    let (at, _) = self.picked(i, 26.0);
                    let d = (at - c).normalize_or(aim);
                    self.harm(i, at, d * 420.0 - vec2(0.0, 90.0), 24.0 * pw, How::Club);
                    let p = &mut self.people.list[i];
                    p.hurt_k = 1.0;
                    p.bleed = p.bleed.max(5.0);
                    hit = true;
                } else {
                    hit |= self.arm_scenery(c + aim * 22.0, 8.0, 14.0, 200.0, (2.0, 30.0));
                    hit |= self.world.raycast(c, c + aim * 26.0, false).is_some();
                }
            }
            ArmK::Sign => {
                // Flat, at chest height, through everyone.
                let v = self.in_arc(c + flat * 28.0, 44.0);
                let v: Vec<usize> = v.into_iter().filter(|i| (self.people.list[*i].chest().x - c.x) * f > -6.0).collect();
                let n = v.len();
                for i in v {
                    let at = self.people.list[i].chest();
                    let up = self.arsenal.dice.0.range(120.0, 260.0);
                    self.harm(i, at, vec2(f * 1000.0, -up), 15.0 * pw, How::Club);
                    hit = true;
                }
                hit |= self.arm_scenery(c + flat * 30.0, 30.0, 34.0, 1000.0, (5.0, 90.0));
                if n >= 3 {
                    self.bonus_text(c + vec2(f * 40.0, -34.0), "ROAD CLOSED", 0xffd060);
                    self.style.add_bonus(30.0 * n as f32);
                }
                if n > 0 {
                    self.cues.push(Cue::Bell(c + flat * 30.0));
                }
            }
            ArmK::Sledge => {
                let low = c + vec2(f * 24.0, 12.0);
                for i in self.in_arc(low, 28.0).into_iter().take(3) {
                    let p = &self.people.list[i];
                    let knee = p.body.p[if self.player.aim_pt.x > p.x { RKNEE } else { LKNEE }];
                    self.harm(i, knee, vec2(f * 420.0, -150.0), 30.0 * pw, How::Club);
                    let p = &mut self.people.list[i];
                    p.broken |= 3;
                    if p.alive {
                        self.bonus_text(knee - vec2(0.0, 10.0), "KNEECAPPED", 0xd8c8a0);
                    }
                    self.cues.push(Cue::Bone(knee));
                    hit = true;
                }
                let at = c + aim * 28.0;
                let before = self.world.broken_total;
                hit |= self.arm_scenery(at, 22.0, 62.0, 900.0, (17.0, 480.0));
                hit |= self.world.broken_total > before + 20;
                self.shake(0.3);
            }
            ArmK::Chain | ArmK::Saw => {}
        }
        if hit {
            self.stop(match kind {
                ArmK::Sledge => 0.09,
                ArmK::Axe => 0.07,
                _ => 0.045,
            });
            self.shake(0.24);
            self.kick(aim, if kind == ArmK::Sledge { 9.0 } else { 6.0 });
            self.cues.push(Cue::PunchHeavy(c + aim * 24.0));
            self.incident(c + aim * 20.0, 1.2);
            self.wear_arm(1);
        }
    }

    /// Slam, holding a found weapon.
    pub(crate) fn arm_slam(&mut self) {
        let Held::Arm { kind, hp } = self.player.held else { return };
        if self.player.swing_t > 0.0 {
            return;
        }
        if self.player.disguised {
            self.reveal();
        }
        let f = self.player.facing;
        let c = self.player.chest();
        let pw = self.player.mods.power;
        let at = self.player.m.pos + vec2(f * 22.0, -4.0);
        self.player.swing_t = swing_dur(self.player.held);
        self.player.swing_hit = true;
        self.cues.push(Cue::Whoosh(c));
        self.cues.push(Cue::Slam(at));
        self.shake(0.4);
        match kind {
            ArmK::Axe => {
                // Down through the middle.
                if let Some(i) = self.in_arc(c + vec2(f * 20.0, 4.0), 24.0).first().copied() {
                    let p = self.people.list[i].chest();
                    self.harm(i, p, vec2(f * 60.0, 260.0), 88.0 * pw, How::Chop);
                    if !self.people.list[i].gone {
                        self.take_off(i, 2, vec2(f, -0.2), How::Chop);
                        self.take_off(i, 0, vec2(-f, -0.6), How::Chop);
                    }
                    self.world.splat(p, 14.0, 220);
                    self.bonus_text(p - vec2(0.0, 26.0), "HALVED", 0xff6040);
                    self.stop(0.12);
                    self.zoom = 0.05;
                    self.incident(p, 2.0);
                }
                self.arm_scenery(at, 20.0, 60.0, 500.0, (7.0, 220.0));
                self.wear_arm(2);
            }
            ArmK::Sledge => {
                self.resolve(Strike { at, dir: vec2(0.0, 1.0), r: 74.0, cell_r: 17.0, cell_p: 520.0 * pw, dmg: 40.0 * pw, imp: 900.0, lift: 420.0, kind: SK::Slam, radial: true });
                for i in self.in_arc(at, 74.0) {
                    self.people.list[i].broken |= 3;
                }
                self.wear_arm(2);
            }
            ArmK::Chain => {
                // Round and round.
                let v = self.in_arc(c, 62.0);
                for i in v.iter().copied() {
                    let q = self.people.list[i].chest();
                    let d = vec2((q.x - c.x).signum(), -0.25);
                    self.harm(i, q, d * 800.0, 24.0 * pw, How::Club);
                    if self.arsenal.dice.0.chance(0.3) {
                        let b = [7, 9, 0][self.arsenal.dice.0.int(0, 3) as usize];
                        self.take_off(i, b, d, How::Hook);
                    }
                }
                self.arm_scenery(c, 58.0, 30.0, 700.0, (0.0, 0.0));
                self.fx.push(Fx::Ring { at: c, r: 20.0, max: 62.0, t: 0.35, col: 0xb0b4ba });
                if !v.is_empty() {
                    self.stop(0.08);
                    self.incident(c, 1.6);
                    self.wear_arm(2);
                }
            }
            ArmK::Gas => {
                self.player.held = Held::Arm { kind, hp: 1 };
                self.wear_arm(1);
            }
            _ => {
                self.resolve(Strike { at, dir: vec2(0.0, 1.0), r: 26.0, cell_r: 7.0, cell_p: 170.0 * pw, dmg: 44.0 * pw, imp: 800.0, lift: 240.0, kind: SK::Club, radial: true });
                let n = if kind == ArmK::Saw { 20 } else { 2.min(hp) };
                self.wear_arm(n);
            }
        }
    }

    // ------------------------------------------------------------- the cutter

    fn step_saw(&mut self, inp: &Input, dt: f32) {
        let on = matches!(self.player.held, Held::Arm { kind: ArmK::Saw, .. }) && inp.punch_h && !self.player.busy() && self.player.alive() && dt > 0.0;
        self.arsenal.sawing = on;
        if !on {
            return;
        }
        if self.player.disguised {
            self.reveal();
        }
        let (c, aim) = (self.player.chest(), self.player.aim);
        if aim.x.abs() > 0.05 {
            self.player.facing = aim.x.signum();
        }
        let tip = c + aim * 25.0;
        if self.tick % 5 == 0 {
            self.cues.push(Cue::Saw(tip));
            for i in self.in_arc(tip, 11.0).into_iter().take(2) {
                let (at, bone) = {
                    let b = &self.people.list[i].body;
                    let bone = b.nearest_bone(tip);
                    let (a, ch) = b.ends[bone];
                    (b.p[a] * 0.5 + b.p[ch] * 0.5, bone)
                };
                if !self.people.list[i].body.attached(self.people.list[i].body.nearest(tip)) {
                    continue;
                }
                self.harm(i, at, aim * 40.0, 6.0, How::Saw);
                self.world.spray_blood(tip, vec2(-aim.x, -0.8).normalize_or(vec2(0.0, -1.0)), 16, 300.0);
                self.player.bloody = (self.player.bloody + 0.03).min(1.0);
                self.shake(0.08);
                // About a quarter of a second to get through anything.
                if self.arsenal.dice.0.chance(0.4) {
                    self.take_off(i, bone, vec2(self.player.facing * 0.5, -0.4), How::Saw);
                    self.stop(0.04);
                }
                self.incident(at, 1.0);
            }
            let before = self.world.broken_total;
            self.arm_scenery(tip, 9.0, 9.0, 60.0, (4.5, 210.0));
            if self.world.broken_total > before {
                self.sparks(tip, vec2(-aim.x, -0.6), 9);
            }
            self.sparks(tip, vec2(-aim.x * 0.6, -0.5), 1);
            self.wear_arm(1);
        }
    }

    // ------------------------------------------------------------- the chain

    fn step_hook(&mut self, dt: f32) {
        let Some(mut h) = self.arsenal.hook.take() else { return };
        if !matches!(self.player.held, Held::Arm { kind: ArmK::Chain, .. }) || !self.player.alive() {
            return;
        }
        let hand = self.player.hand();
        h.t += dt;
        if !h.back {
            let n = ((h.vel.length() * dt) / 3.0).ceil().max(1.0) as i32;
            let st = h.vel * dt / n as f32;
            for _ in 0..n {
                h.pos += st;
                let dir = h.vel.normalize_or(vec2(1.0, 0.0));
                if let Some(i) = self.people.list.iter().position(|p| !p.gone && !p.held && (p.body.p[p.body.nearest(h.pos)] - h.pos).length() < 6.0) {
                    // In under the ribs.
                    let at = self.people.list[i].chest();
                    self.harm(i, at, -dir * 170.0 - vec2(0.0, 60.0), 17.0, How::Hook);
                    let p = &mut self.people.list[i];
                    p.bleed = p.bleed.max(6.0);
                    if p.role.is_force() && !p.disarmed {
                        // The gun doesn't make the trip.
                        p.broken |= 8;
                    }
                    h.who = Some(p.id);
                    h.back = true;
                    self.world.spray_blood(at, dir, 24, 260.0);
                    self.cues.push(Cue::Sever(at));
                    self.stop(0.05);
                    self.shake(0.2);
                    self.kick(-dir, 6.0);
                    self.incident(at, 1.4);
                    self.wear_arm(1);
                    break;
                }
                if let Some(ri) = self.rivals.iter().position(|r| r.fighting() && (r.chest() - h.pos).length() < 14.0) {
                    self.rival_hit(ri, 24.0, -dir * 900.0);
                    h.back = true;
                    self.cues.push(Cue::Sever(h.pos));
                    self.wear_arm(1);
                    break;
                }
                if let Some(v) = self.vehicles.list.iter_mut().find(|v| !v.gone && v.state != VState::Held && v.contains(h.pos, 1.0)) {
                    // Vehicles come as well.
                    v.state = VState::Loose;
                    v.by_player = true;
                    v.vel = -dir * 520.0 + vec2(0.0, -260.0);
                    v.av = -dir.x * 2.0;
                    h.back = true;
                    self.cues.push(Cue::CarHit(h.pos));
                    self.shake(0.3);
                    self.wear_arm(1);
                    break;
                }
                if kind(self.world.get(h.pos.x as i32, h.pos.y as i32)) == Kind::Solid {
                    self.world.blast(h.pos.x, h.pos.y, 4.0, 90.0, -dir * 160.0);
                    self.sparks(h.pos, -dir, 6);
                    self.cues.push(Cue::CarHit(h.pos));
                    h.back = true;
                    break;
                }
            }
            if h.t > 0.17 {
                h.back = true;
            }
            self.arsenal.hook = Some(h);
            return;
        }
        // Coming back, with or without.
        if let Some(id) = h.who {
            let i = self.people.list.iter().position(|p| p.id == id && !p.gone && !p.held);
            let Some(i) = i else {
                h.who = None;
                self.arsenal.hook = Some(h);
                return;
            };
            let p = &mut self.people.list[i];
            let to = hand - p.body.p[CHEST];
            p.ragdoll = true;
            p.body.asleep = false;
            p.down_t = 0.0;
            p.by_player = true;
            if to.length() < 17.0 || h.t > 0.9 {
                // At your feet.
                for k in 0..p.body.p.len() {
                    p.body.o[k] = p.body.p[k] - vec2(0.0, 40.0) * DT;
                }
                p.thrown = 0.0;
                let at = p.body.p[CHEST];
                if to.length() < 40.0 {
                    self.bonus_text(at - vec2(0.0, 24.0), "COME HERE", 0xe8c890);
                }
                self.cues.push(Cue::Land(at, 0.5));
                return;
            }
            let v = to.normalize_or_zero() * 880.0;
            for k in 0..p.body.p.len() {
                let old = p.body.vel(k);
                let w = if k == CHEST || k == NECK { 0.6 } else { 0.16 };
                p.body.o[k] = p.body.p[k] - old.lerp(v, w) * DT;
            }
            // Anybody in the way goes over.
            p.thrown = p.thrown.max(0.12);
            h.pos = p.body.p[CHEST];
        } else {
            let to = hand - h.pos;
            let step = 1500.0 * dt;
            if to.length() < step + 6.0 || h.t > 1.2 {
                return;
            }
            h.pos += to.normalize_or_zero() * step;
        }
        self.arsenal.hook = Some(h);
    }

    /// Hurt a supe with something that isn't a fist, banner and all.
    pub(crate) fn rival_hit(&mut self, ri: usize, dmg: f32, imp: Vec2) {
        let r = &mut self.rivals[ri];
        let broke = r.hurt(dmg, imp);
        let (at, name) = (r.chest(), r.kind.name());
        self.world.spray_blood(at, imp.normalize_or_zero(), 12, 240.0);
        if broke {
            self.slowmo = 0.9;
            self.slow_k = 0.2;
            self.impact_at = at;
            self.impact = 0.08;
            self.banner = Some((format!("{} IS BROKEN", name), "Get to them. Press E to absorb.".into(), 3.0));
        }
    }

    // ------------------------------------------------------------- thrown

    pub(crate) fn arm_throw(&mut self) {
        let Held::Arm { kind, hp } = self.player.held else { return };
        if self.player.disguised {
            self.reveal();
        }
        let aim = self.player.aim;
        let from = self.player.hand();
        let (v, av, life) = match kind {
            ArmK::Axe => (920.0, 26.0, 1.6),
            ArmK::Sign => (860.0, 30.0, 1.5),
            ArmK::Sledge => (760.0, 17.0, 1.6),
            ArmK::Stake => (1050.0, 0.0, 1.3),
            ArmK::Shard => (900.0, 20.0, 1.2),
            ArmK::Gas => (420.0, 0.0, 1.7),
            ArmK::Saw => (430.0, 0.0, 3.4),
            ArmK::Chain => (780.0, 22.0, 1.0),
            ArmK::Stool | ArmK::Bottle => (820.0, 16.0, 1.6),
        };
        self.arsenal.tags += 1;
        let f = if aim.x < 0.0 { -1.0 } else { 1.0 };
        let mut l = Loose::lying(kind, hp, from);
        l.vel = aim * v * self.player.mods.throw + self.player.m.vel * 0.4;
        l.av = av * f;
        l.ang = aim.y.atan2(aim.x);
        l.fly = life;
        l.tag = 1_000_000 + self.arsenal.tags;
        self.arsenal.loose.push(l);
        self.arsenal.hook = None;
        self.spent();
        self.cues.push(Cue::Whoosh(from));
        if kind == ArmK::Gas {
            self.cues.push(Cue::GasLeak(from));
        }
    }

    /// Leave a weapon in someone.
    fn lodge(&mut self, kind: ArmK, hp: u8, i: usize, at: Vec2, dir: Vec2) {
        let p = &self.people.list[i];
        let point = p.body.nearest(at);
        let mut l = Loose::lying(kind, hp, at);
        l.ang = dir.y.atan2(dir.x);
        l.lodged = Lodged::Body { id: p.id, point };
        self.arsenal.loose.push(l);
    }

    fn step_loose(&mut self, dt: f32) {
        if dt <= 0.0 {
            return;
        }
        let mut list = std::mem::take(&mut self.arsenal.loose);
        let mut keep: Vec<Loose> = Vec::with_capacity(list.len());
        for mut l in list.drain(..) {
            let alive = if l.fly > 0.0 { self.fly_arm(&mut l, dt) } else { self.lie_arm(&mut l, dt) };
            if alive {
                keep.push(l);
            }
        }
        // Anything that landed something new while we were at it.
        keep.append(&mut self.arsenal.loose);
        self.arsenal.loose = keep;
    }

    fn lie_arm(&mut self, l: &mut Loose, dt: f32) -> bool {
        if l.kind == ArmK::Gas && (l.pos.x - self.cam.x).abs() < 900.0 {
            // Fire, a blast or a bullet and it goes.
            let (x, y) = (l.pos.x as i32, l.pos.y as i32);
            let lit = self.tick % 6 == 0 && (-1..=1).any(|a| (-1..=1).any(|b| self.world.get(x + a * 5, y + b * 5) == FIRE));
            let hit = self.arsenal.blasts.iter().any(|(at, r)| (*at - l.pos).length() < *r);
            let shot = self.proj.iter().find(|p| matches!(p.kind, ProjK::Bullet { .. } | ProjK::Shot { .. }) && seg_dist(l.pos, p.pos - p.vel * dt, p.pos) < 6.0);
            // (Theirs, if it was their bullet: and then it's you it hurts.)
            let theirs = shot.map(|p| matches!(p.kind, ProjK::Bullet { .. })).unwrap_or(false);
            if lit || hit || shot.is_some() {
                self.arsenal.blasts.clear();
                self.explode(l.pos, 22.0, 280.0, !theirs);
                return false;
            }
        }
        match l.lodged {
            Lodged::Body { id, point } => {
                match self.people.list.iter().find(|p| p.id == id && !p.gone) {
                    Some(p) => {
                        let b = &p.body;
                        l.pos = b.p[point.min(b.p.len() - 1)];
                        l.vel = b.vel(point.min(b.p.len() - 1)) * 0.4;
                    }
                    None => l.lodged = Lodged::No,
                }
                return true;
            }
            Lodged::Wall => {
                let tip = l.pos + Vec2::from_angle(l.ang) * (l.kind.len() * 0.5);
                if (-2..=2).any(|a| (-2..=2).any(|b| self.world.body_blocked(tip.x as i32 + a, tip.y as i32 + b))) {
                    return true;
                }
                l.lodged = Lodged::No;
                l.rest = false;
            }
            Lodged::No => {}
        }
        if l.rest {
            // Only wakes when the floor goes.
            if self.tick % 8 == 0 && (l.pos.x - self.cam.x).abs() < 900.0 {
                let y = l.pos.y as i32;
                l.rest = (0..=(l.kind.len() * 0.5 + 3.0) as i32).any(|d| self.world.walk_blocked(l.pos.x as i32, y + d));
            }
            return true;
        }
        l.vel.y += 1000.0 * self.world.grav_at(l.pos.y) * dt;
        let np = l.pos + l.vel * dt;
        l.ang += l.av * dt;
        if self.world.walk_blocked(np.x as i32, np.y as i32 + 1) {
            let floor = !self.world.walk_blocked(np.x as i32, l.pos.y as i32);
            if floor && l.vel.y > 120.0 {
                self.cues.push(if matches!(l.kind, ArmK::Bottle | ArmK::Stool | ArmK::Stake | ArmK::Shard) { Cue::Land(l.pos, 0.3) } else { Cue::CarHit(l.pos) });
            }
            l.vel = if floor { vec2(l.vel.x * 0.55, -l.vel.y * 0.25) } else { vec2(-l.vel.x * 0.3, l.vel.y) };
            l.av *= 0.5;
            // Settle flat.
            let flat = (l.ang / std::f32::consts::PI).round() * std::f32::consts::PI;
            l.ang += (flat - l.ang) * 0.5;
            if l.vel.length() < 45.0 {
                l.ang = flat;
                l.vel = Vec2::ZERO;
                l.rest = true;
            }
        } else {
            l.pos = np;
        }
        l.pos.y < self.world.h as f32 + 60.0
    }

    /// One tick of a thrown weapon. False when it's gone.
    fn fly_arm(&mut self, l: &mut Loose, dt: f32) -> bool {
        l.fly -= dt;
        let g = self.world.grav_at(l.pos.y);
        let k = l.kind;
        match k {
            ArmK::Gas => {
                // The valve's gone. It goes where it's pointing, more or less, faster and faster.
                let turn = ((l.fly * 23.0).sin() * 3.4 + (l.fly * 9.0).cos() * 2.2) * dt;
                l.ang += turn;
                let d = Vec2::from_angle(l.ang);
                l.vel = l.vel.lerp(d * 1000.0, (dt * 5.0).min(1.0));
                let back = l.pos - d * 7.0;
                for _ in 0..2 {
                    let j = self.arsenal.dice.0.sym() * 40.0;
                    self.world.parts_push(Particle { x: back.x, y: back.y, vx: -d.x * 200.0 + j, vy: -d.y * 200.0 - j, col: 0xe8ecec, kind: PK::Smoke, mat: AIR, life: 0.7, size: 2 });
                }
                self.sparks(back, -d, 2);
            }
            ArmK::Saw => return self.run_saw(l, dt),
            ArmK::Sign => l.vel.y += 90.0 * g * dt,
            ArmK::Stake => {
                l.vel.y += 240.0 * g * dt;
                l.ang = l.vel.y.atan2(l.vel.x);
            }
            _ => l.vel.y += 620.0 * g * dt,
        }
        l.ang += l.av * dt;
        let step = l.vel * dt;
        let n = (step.length() / 2.0).ceil().max(1.0) as i32;
        let pw = self.player.mods.power;
        for _ in 0..n {
            l.pos += step / n as f32;
            let q = l.pos;
            let dir = l.vel.normalize_or(vec2(1.0, 0.0));
            // Supes and vehicles.
            if let Some(ri) = self.rivals.iter().position(|r| r.fighting() && (r.chest() - q).length() < 14.0) {
                let dmg = match k {
                    ArmK::Axe | ArmK::Stake => 60.0,
                    ArmK::Sledge => 75.0,
                    ArmK::Sign => 45.0,
                    ArmK::Gas => 30.0,
                    _ => 22.0,
                };
                self.rival_hit(ri, dmg * pw, dir * if k == ArmK::Sledge { 1300.0 } else { 500.0 });
                self.stop(0.07);
                return self.end_flight(l, -dir * 160.0 + vec2(0.0, -140.0));
            }
            let car = self.vehicles.list.iter_mut().find(|v| !v.gone && v.state != VState::Held && v.contains(q, 0.0));
            if let Some(v) = car {
                v.hurt(if k == ArmK::Sledge { 120.0 } else { 45.0 } * pw, dir * if k == ArmK::Sledge { 700.0 } else { 150.0 }, true);
                self.cues.push(Cue::CarHit(q));
                self.sparks(q, -dir, 8);
                return self.end_flight(l, -dir * 120.0 + vec2(0.0, -160.0));
            }
            // People.
            let who = self.people.list.iter().enumerate().position(|(_, p)| {
                !p.gone && !p.held && p.skewer != l.tag && !l.hit.contains(&p.id) && {
                    let d = (p.body.p[p.body.nearest(q)] - q).length();
                    d < if k == ArmK::Sign { 6.5 } else { 5.0 }
                }
            });
            if let Some(i) = who {
                l.hit.push(self.people.list[i].id);
                match k {
                    ArmK::Axe => {
                        let q = self.past_the_arm(i, q, 9.0);
                        self.harm(i, q, dir * 420.0, 68.0 * pw, How::Chop);
                        self.stop(0.07);
                        self.shake(0.2);
                        if self.people.list[i].gone {
                            continue;
                        }
                        self.people.list[i].bleed = self.people.list[i].bleed.max(12.0);
                        self.cues.push(Cue::Sever(q));
                        self.lodge(ArmK::Axe, l.hp.saturating_sub(1).max(1), i, q, dir);
                        self.bonus_text(q - vec2(0.0, 20.0), "HOLD THAT FOR ME", 0xe8c890);
                        self.incident(q, 1.6);
                        return false;
                    }
                    ArmK::Sign => {
                        // Clean through, at whatever height that was.
                        let bone = self.people.list[i].body.nearest_bone(q);
                        self.take_off(i, if bone == 1 { 0 } else { bone }, dir, How::Chop);
                        l.vel *= 0.93;
                        self.stop(0.035);
                        self.shake(0.15);
                        let n = l.hit.len();
                        if n >= 2 {
                            self.bonus_text(q - vec2(0.0, 14.0 + 8.0 * n as f32), ["", "", "GIVE WAY", "NO ENTRY", "ONE WAY"][n.min(4)], 0xffc060);
                            self.style.add_bonus(35.0 * n as f32);
                        }
                        self.incident(q, 1.6);
                        if n >= 5 {
                            return self.end_flight(l, l.vel * 0.2);
                        }
                    }
                    ArmK::Stake => {
                        let tag = l.tag;
                        let on = self.people.list.iter().filter(|p| p.skewer == tag).count();
                        if on >= 2 {
                            continue;
                        }
                        let mut cues = std::mem::take(&mut self.cues);
                        self.people.impale(i, q, dir, tag, &mut self.world, &mut cues);
                        self.cues = cues;
                        l.vel *= 0.92;
                        self.violence_t = 3.0;
                        self.stop(0.05);
                        self.shake(0.25);
                    }
                    ArmK::Sledge => {
                        self.harm(i, q, dir * 1250.0 - vec2(0.0, 160.0), 70.0 * pw, How::Throw);
                        if !self.people.list[i].gone {
                            self.people.list[i].thrown = 0.9;
                        }
                        l.vel *= 0.6;
                        self.stop(0.06);
                    }
                    ArmK::Shard => {
                        let q = self.past_the_arm(i, q, 9.0);
                        self.harm(i, q, dir * 160.0, 30.0 * pw, How::Stab);
                        self.people.list[i].bleed = self.people.list[i].bleed.max(20.0);
                        self.lodge(ArmK::Shard, 1, i, q, dir);
                        return false;
                    }
                    ArmK::Bottle => {
                        self.harm(i, q, dir * 320.0, 20.0 * pw, How::Throw);
                        self.bottle_burst(q);
                        return false;
                    }
                    ArmK::Stool => {
                        self.harm(i, q, dir * 800.0 - vec2(0.0, 150.0), 34.0 * pw, How::Throw);
                        self.debris(q, 0x8a5a34, 12);
                        self.drop_arm(ArmK::Stake, ArmK::Stake.wear(), q, -dir * 90.0 - vec2(0.0, 200.0));
                        return false;
                    }
                    ArmK::Chain => {
                        self.harm(i, q, dir * 300.0, 8.0, How::Hook);
                        self.tie_up(i, q);
                        return false;
                    }
                    ArmK::Gas => {
                        // They come along.
                        self.harm(i, q, dir * 700.0, 12.0, How::Blast);
                        let p = &mut self.people.list[i];
                        if !p.gone {
                            p.ragdoll = true;
                            for k in 0..p.body.p.len() {
                                p.body.o[k] = p.body.p[k] - l.vel * 0.9 * DT;
                            }
                        }
                    }
                    ArmK::Saw => {}
                }
                self.cues.push(Cue::PunchHeavy(q));
                continue;
            }
            // Walls.
            let m = self.world.get(q.x as i32, q.y as i32);
            if m == GLASS {
                self.world.blast(q.x, q.y, 9.0, 30.0, dir * 200.0);
                continue;
            }
            if kind(m) != Kind::Solid {
                continue;
            }
            match k {
                ArmK::Gas => {
                    self.explode(q, 24.0, 300.0, true);
                    return false;
                }
                ArmK::Bottle | ArmK::Shard => {
                    self.bottle_burst(q);
                    return false;
                }
                ArmK::Sledge => {
                    self.world.blast(q.x, q.y, 15.0, 430.0 * pw, dir * 420.0);
                    self.cues.push(Cue::Smash(q, 0.9));
                    self.shake(0.3);
                    l.vel *= 0.55;
                    if l.vel.length() < 330.0 {
                        return self.end_flight(l, -dir * 60.0);
                    }
                }
                ArmK::Stool => {
                    self.debris(q, 0x8a5a34, 12);
                    self.cues.push(Cue::Smash(q, 0.4));
                    self.drop_arm(ArmK::Stake, ArmK::Stake.wear(), q - dir * 6.0, -dir * 90.0 - vec2(0.0, 160.0));
                    return false;
                }
                ArmK::Axe | ArmK::Sign | ArmK::Stake => {
                    // It goes in, and stays.
                    self.cues.push(Cue::Smash(q, 0.5));
                    self.sparks(q, -dir, 6);
                    self.shake(0.12);
                    if k == ArmK::Stake {
                        let mut hung = 0;
                        for p in self.people.list.iter_mut().filter(|p| p.skewer == l.tag && !p.gone) {
                            p.pin = Some(q - dir * (3.0 + 5.0 * hung as f32));
                            p.skewer = 0;
                            hung += 1;
                        }
                        if hung > 0 {
                            // The end of it in the wall is what holds them (`Person::pin`).
                            for d in 0..4 {
                                let c = q + dir * d as f32;
                                self.world.set(c.x as i32, c.y as i32, POST);
                            }
                            self.world.splat(q, 12.0, 220);
                            self.world.spray_blood(q, -dir, 26, 240.0);
                            self.bonus_text(q - vec2(0.0, 26.0), "PINNED UP", 0xff6040);
                            self.style.add_bonus(60.0);
                            self.stop(0.08);
                        }
                    }
                    l.fly = 0.0;
                    l.pos = q - dir * (k.len() * 0.5 - 3.0);
                    l.ang = dir.y.atan2(dir.x);
                    l.vel = Vec2::ZERO;
                    l.av = 0.0;
                    l.lodged = Lodged::Wall;
                    l.hp = l.hp.saturating_sub(1).max(1);
                    return true;
                }
                _ => return self.end_flight(l, -dir * 90.0),
            }
        }
        if k == ArmK::Stake {
            let d = l.vel.normalize_or(vec2(1.0, 0.0));
            let mut n = 0;
            for p in self.people.list.iter_mut().filter(|p| p.skewer == l.tag) {
                if l.fly > 0.0 {
                    p.pin = Some(l.pos - d * (2.0 + 5.0 * n as f32));
                    n += 1;
                } else {
                    p.pin = None;
                    p.skewer = 0;
                }
            }
        }
        if l.fly <= 0.0 {
            if k == ArmK::Gas {
                self.explode(l.pos, 24.0, 300.0, true);
                return false;
            }
            let v = l.vel * 0.5;
            return self.end_flight(l, v);
        }
        true
    }

    /// It's done what it's going to; it drops where it is.
    fn end_flight(&mut self, l: &mut Loose, vel: Vec2) -> bool {
        for p in self.people.list.iter_mut().filter(|p| l.tag > 0 && p.skewer == l.tag) {
            p.pin = None;
            p.skewer = 0;
        }
        l.fly = 0.0;
        l.vel = vel;
        l.hit.clear();
        match l.kind {
            ArmK::Gas => {
                self.explode(l.pos, 24.0, 300.0, true);
                return false;
            }
            ArmK::Bottle => {
                self.bottle_burst(l.pos);
                return false;
            }
            _ => {}
        }
        l.pos += vel.normalize_or_zero() * 3.0;
        l.hp = l.hp.saturating_sub(1).max(1);
        true
    }

    /// Glass everywhere, and in everyone.
    fn bottle_burst(&mut self, at: Vec2) {
        self.glass(at, 34);
        for i in self.in_arc_from(at, 24.0) {
            let q = self.people.list[i].body.p[self.people.list[i].body.nearest(at)];
            self.harm(i, q, (q - at) * 6.0, 9.0, How::Stab);
            let p = &mut self.people.list[i];
            p.bleed = p.bleed.max(14.0);
            p.blood -= 14.0;
        }
        self.incident(at, 0.9);
    }

    fn in_arc_from(&self, at: Vec2, r: f32) -> Vec<usize> {
        self.people.list.iter().enumerate().filter(|(_, p)| !p.gone && !p.held && (p.body.p[p.body.nearest(at)] - at).length() < r).map(|(i, _)| i).collect()
    }

    /// The cutter, thrown still running: along the pavement at ankle height until it stalls.
    fn run_saw(&mut self, l: &mut Loose, dt: f32) -> bool {
        l.vel.y += 1000.0 * self.world.grav_at(l.pos.y) * dt;
        let f = if l.vel.x < 0.0 { -1.0 } else { 1.0 };
        let nx = l.pos.x + l.vel.x * dt;
        let ny = l.pos.y + l.vel.y * dt;
        if self.world.walk_blocked(l.pos.x as i32, ny as i32 + 4) {
            // On the ground it pulls itself along.
            l.vel.y = -self.arsenal.dice.0.f() * 40.0;
            l.vel.x += (f * 250.0 - l.vel.x) * (dt * 4.0).min(1.0);
            l.ang = if f > 0.0 { 0.12 } else { std::f32::consts::PI - 0.12 };
            self.sparks(l.pos + vec2(f * 7.0, 3.0), vec2(-f, -0.5), 2);
        } else {
            l.pos.y = ny;
        }
        if self.world.walk_blocked((nx + f * 8.0) as i32, l.pos.y as i32) {
            self.world.blast(nx + f * 8.0, l.pos.y - 2.0, 7.0, 210.0, vec2(-f * 60.0, -40.0));
            self.sparks(l.pos + vec2(f * 8.0, 0.0), vec2(-f, -0.6), 12);
            l.vel.x *= 0.8;
        } else {
            l.pos.x = nx;
        }
        if self.tick % 5 == 0 {
            self.cues.push(Cue::Saw(l.pos));
        }
        for i in self.in_arc_from(l.pos + vec2(f * 6.0, 0.0), 9.0) {
            let p = &self.people.list[i];
            if l.hit.contains(&p.id) {
                continue;
            }
            l.hit.push(p.id);
            let bone = if p.standing() { [4, 6][(p.id % 2) as usize] } else { p.body.nearest_bone(l.pos) };
            let at = p.chest();
            self.take_off(i, bone, vec2(f * 0.4, -0.7), How::Saw);
            self.stop(0.03);
            self.incident(at, 1.4);
        }
        if l.fly <= 0.0 {
            l.vel = vec2(f * 40.0, 0.0);
            l.hp = l.hp.saturating_sub(40);
            l.hit.clear();
            l.fly = 0.0;
            if l.hp == 0 {
                self.debris(l.pos, 0x7a7e84, 8);
                return false;
            }
        }
        true
    }

    // ------------------------------------------------------------- cones

    fn step_cones(&mut self, dt: f32) {
        if dt <= 0.0 || self.arsenal.cones.is_empty() {
            return;
        }
        let you = self.player.m.pos;
        let pv = self.player.m.vel;
        let gy = self.world.grav_k;
        let mut kicked = None;
        for c in self.arsenal.cones.iter_mut().filter(|c| (c.pos.x - you.x).abs() < 700.0) {
            if (c.pos - you).length() < 13.0 && pv.length() > 200.0 {
                c.vel = vec2(pv.x * 1.2, -260.0);
                c.av = pv.x.signum() * 14.0;
                c.pos.y -= 2.0;
                kicked = Some(c.pos);
            }
            for (at, r) in self.arsenal.blasts.iter() {
                let d = c.pos - *at;
                if d.length() < *r {
                    c.vel = d.normalize_or(vec2(0.0, -1.0)) * 420.0 + vec2(0.0, -240.0);
                    c.av = 12.0 * d.x.signum();
                    c.pos.y -= 2.0;
                }
            }
            if c.vel == Vec2::ZERO && self.world.walk_blocked(c.pos.x as i32, c.pos.y as i32) {
                continue;
            }
            c.vel.y += 1000.0 * gy * dt;
            let np = c.pos + c.vel * dt;
            c.ang += c.av * dt;
            if self.world.walk_blocked(np.x as i32, np.y as i32) {
                if c.vel.y > 90.0 {
                    c.vel = vec2(c.vel.x * 0.6, -c.vel.y * 0.4);
                    c.av *= 0.6;
                } else {
                    c.vel = Vec2::ZERO;
                    c.av = 0.0;
                    // Up again, or on its side.
                    c.ang = (c.ang / std::f32::consts::FRAC_PI_2).round() * std::f32::consts::FRAC_PI_2;
                }
            } else {
                c.pos = np;
            }
        }
        if let Some(at) = kicked {
            self.cues.push(Cue::Kick(at));
        }
    }
}
