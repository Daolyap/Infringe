//! You. The controller is built for feel first: snappy acceleration, coyote time, a jump buffer,
//! half gravity at the apex, a cut when you let go, corner slips, kerb steps. Walking and jumping
//! never break anything; sprint, dash, boost, punches and slams do, and each one says so.

use super::mover::{Mover, Ram};
use super::world::World;
use super::Cue;
use macroquad::math::{vec2, Vec2};

pub const HW: i32 = 6;
pub const PH: i32 = 38;
pub const GRAV: f32 = 1500.0;
pub const RUN: f32 = 235.0;
pub const SPRINT: f32 = 440.0;
pub const RAM_SPEED: f32 = 380.0;
pub const JUMP_V: f32 = 570.0;
pub const FALL_MAX: f32 = 1150.0;
pub const FLY_MAX: f32 = 310.0;
pub const BOOST: f32 = 780.0;
/// Force a second spent boosting, and per cell broken by ramming.
pub const BOOST_DRAIN: f32 = 9.0;
pub const RAM_DRAIN: f32 = 0.03;
pub const DASH_V: f32 = 860.0;
/// Flying faster than this for `BOOM_T` seconds breaks the sound barrier.
pub const SUPER_SPEED: f32 = 600.0;
pub const BOOM_T: f32 = 0.8;
pub const DASH_T: f32 = 0.13;
pub const COYOTE: f32 = 0.09;
pub const BUFFER: f32 = 0.13;

#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    pub jump_p: bool,
    pub jump_h: bool,
    pub dash_p: bool,
    pub dash_h: bool,
    pub punch_p: bool,
    pub punch_h: bool,
    pub grab_p: bool,
    pub slam_p: bool,
    pub power_p: bool,
    pub power_h: bool,
    pub use_p: bool,
    pub disguise_p: bool,
    pub drop_p: bool,
    /// The hunting sense (`arsenal.rs`).
    pub sense_p: bool,
    pub sense_h: bool,
    /// The call key held (`support.rs`): the move keys enter the signal.
    pub call_h: bool,
    pub select: Option<usize>,
    pub aim: Vec2,
}

impl Input {
    pub fn axis(&self) -> Vec2 {
        vec2((self.right as i32 - self.left as i32) as f32, (self.down as i32 - self.up as i32) as f32)
    }
}

/// Seconds you can run up a wall per jump.
pub const WALL_RUN: f32 = 0.7;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PState {
    Free,
    Punch { t: f32, kind: u8, hit: bool, dir: Vec2 },
    Charge { t: f32 },
    Smash { t: f32, k: f32, dir: Vec2, hit: bool },
    Dive,
    Stun { t: f32 },
    Knocked { t: f32 },
    Harvest { t: f32 },
    Absorb { t: f32 },
    Clash,
    Dead { t: f32 },
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Held {
    None,
    Person(usize),
    Car(usize),
    /// A lamp post torn out of the pavement: a club with `hp` good hits left in it.
    Club { hp: u8 },
    /// Something found lying about, with `hp` uses left in it (`arsenal.rs`).
    Arm { kind: super::arsenal::ArmK, hp: u8 },
}

/// How long a swing of whatever you're holding takes.
pub const SWING_T: f32 = 0.3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SK {
    Jab,
    Cross,
    Hay,
    Smash,
    Slam,
    Stomp,
    Land,
    Ram,
    /// A dive off a wall run or a wall kick.
    WallRun,
    /// A swing of something you're holding.
    Club,
    /// A found weapon on supes, vehicles and walls (people are `arsenal.rs`'s own business).
    Arm,
}

/// A blow for the game to resolve against cells, people, cars and supes.
#[derive(Clone, Copy, Debug)]
pub struct Strike {
    pub at: Vec2,
    pub dir: Vec2,
    pub r: f32,
    pub cell_r: f32,
    pub cell_p: f32,
    pub dmg: f32,
    pub imp: f32,
    pub lift: f32,
    pub kind: SK,
    /// Radial (slams) rather than along `dir`.
    pub radial: bool,
}

/// What the skill tree and absorbed powers change.
#[derive(Clone, Copy, Debug)]
pub struct Mods {
    pub hp: f32,
    pub power: f32,
    pub speed: f32,
    pub regen: f32,
    pub charge: f32,
    pub harvest: f32,
    pub armour: f32,
    pub energy_regen: f32,
    pub parasite: bool,
    /// Hunger burn multiplier.
    pub hunger: f32,
    /// Throw strength.
    pub throw: f32,
    /// Bullet damage taken.
    pub bullet: f32,
    /// Dash recharge speed.
    pub reflex: f32,
}

impl Default for Mods {
    fn default() -> Self {
        Mods { hp: 1.0, power: 1.0, speed: 1.0, regen: 1.0, charge: 1.0, harvest: 1.0, armour: 1.0, energy_regen: 1.0, parasite: false, hunger: 1.0, throw: 1.0, bullet: 1.0, reflex: 1.0 }
    }
}

#[derive(Clone)]
pub struct Player {
    pub m: Mover,
    pub facing: f32,
    pub state: PState,
    pub flying: bool,
    pub coyote: f32,
    pub jump_buf: f32,
    pub jump_cut: bool,
    pub dash_t: f32,
    pub dash_dir: Vec2,
    pub dash_cool: f32,
    pub sprint: bool,
    pub hp: f32,
    pub max_hp: f32,
    pub energy: f32,
    /// Force doesn't come back until this runs out (set by using a power).
    pub energy_delay: f32,
    /// Hunger: the borrowed body runs on biomass. Harvest to feed it.
    pub biomass: f32,
    /// How fast biomass burns (difficulty).
    pub hunger_k: f32,
    /// Incoming damage multiplier (difficulty).
    pub dmg_taken: f32,
    /// Caught in a net: can't move until you tear out (mash).
    pub net: f32,
    pub since_hurt: f32,
    pub combo: u8,
    pub combo_t: f32,
    pub punch_buf: f32,
    pub held: Held,
    /// A stolen gun and its rounds (only fired while disguised).
    pub gun: Option<(super::people::Weapon, i32)>,
    pub gun_cool: f32,
    pub aim: Vec2,
    pub aim_pt: Vec2,
    pub land_k: f32,
    pub phase: f32,
    pub disguised: bool,
    pub iframes: f32,
    pub hit_flash: f32,
    pub mods: Mods,
    pub grab_req: bool,
    pub throw_req: bool,
    pub harvest_req: bool,
    pub slam_held_req: bool,
    pub parasite_used: bool,
    pub peak_fall: f32,
    pub hold_t: f32,
    /// Seconds of running up a wall left this jump.
    pub wall_run: f32,
    /// Time since the last wall kick (a dive soon after is a wall-run slam).
    pub kick_t: f32,
    /// Time since you last ran up a wall.
    pub run_t: f32,
    /// This dive started off a wall.
    pub wall_dive: bool,
    /// Wall slams with the person you're holding.
    pub wall_slams: u8,
    /// Blood on you (0-1): from eating, absorbing and killing up close. Shows on your figure,
    /// fades slowly, washes off in rain or water; a bloody disguise draws looks.
    pub bloody: f32,
    /// Your human shape's clothes: coat, hair, trousers. Witnesses describe the coat.
    pub coat: u32,
    pub hair: u32,
    pub pants: u32,
    /// Accessibility: holding a button counts as mashing it.
    pub qte_hold: bool,
    mash_k: f32,
    pub punch_hold: f32,
    pub boosting: bool,
    /// Just rammed through something: acceleration is weak for a moment.
    pub ram_slow: f32,
    pub trail: Vec<(Vec2, f32)>,
    /// Past the sound barrier: punches and dives land like bombs.
    pub supersonic: bool,
    /// Seconds of fast flight towards the barrier.
    pub boom_t: f32,
    /// The barrier broke this step (for the game's boom).
    pub boomed: bool,
    /// A supersonic blow landed this step: where, and how big.
    pub super_hit: Option<(Vec2, f32)>,
    /// The current punch / dive was started past the barrier.
    pub super_punch: bool,
    pub super_dive: bool,
    /// Supersonic lingers this long after you slow.
    pub super_grace: f32,
    /// Swinging what you hold: requested, the swing's time left, whether it's landed, and how
    /// many swings the body in your hand has taken.
    pub swing_req: bool,
    pub swing_t: f32,
    pub swing_hit: bool,
    pub swings: u8,
    /// How much faster your punches come (`life/diet.rs`).
    pub quick: f32,
    /// The next hit does nothing (`life/trophy.rs`), and it just did.
    pub ward: bool,
    pub warded: bool,
}

impl Player {
    pub fn new(at: Vec2, mods: Mods) -> Player {
        let max_hp = 220.0 * mods.hp;
        Player {
            m: Mover::new(at, HW, PH),
            facing: 1.0,
            state: PState::Free,
            flying: false,
            coyote: 0.0,
            jump_buf: 0.0,
            jump_cut: false,
            dash_t: 0.0,
            dash_dir: vec2(1.0, 0.0),
            dash_cool: 0.0,
            sprint: false,
            hp: max_hp,
            max_hp,
            energy: 100.0,
            energy_delay: 0.0,
            biomass: 70.0,
            hunger_k: 1.0,
            dmg_taken: 1.0,
            net: 0.0,
            since_hurt: 10.0,
            combo: 0,
            combo_t: 0.0,
            punch_buf: 0.0,
            held: Held::None,
            gun: None,
            gun_cool: 0.0,
            aim: vec2(1.0, 0.0),
            aim_pt: at,
            land_k: 0.0,
            phase: 0.0,
            disguised: false,
            iframes: 0.0,
            hit_flash: 0.0,
            mods,
            grab_req: false,
            throw_req: false,
            harvest_req: false,
            slam_held_req: false,
            parasite_used: false,
            peak_fall: 0.0,
            hold_t: 0.0,
            wall_run: WALL_RUN,
            kick_t: 9.0,
            run_t: 9.0,
            wall_dive: false,
            wall_slams: 0,
            bloody: 0.0,
            coat: 0x4a4a52,
            hair: 0x2a2018,
            pants: 0x2a2a30,
            qte_hold: false,
            mash_k: 0.0,
            punch_hold: 0.0,
            boosting: false,
            ram_slow: 0.0,
            supersonic: false,
            boom_t: 0.0,
            boomed: false,
            super_hit: None,
            super_punch: false,
            super_dive: false,
            super_grace: 0.0,
            swing_req: false,
            swing_t: 0.0,
            swing_hit: false,
            swings: 0,
            quick: 1.0,
            ward: false,
            warded: false,
            trail: Vec::new(),
        }
    }

    /// Which side a wall is touching you on in the air (-1, 1), or 0.
    pub fn wall_side(&self, w: &World) -> i32 {
        let (x, y) = (self.m.pos.x as i32, self.m.pos.y as i32);
        let hw = self.m.hw;
        for side in [-1, 1] {
            let cx = if side < 0 { x - hw - 1 } else { x + hw };
            let rows = [y - self.m.h / 3, y - self.m.h * 2 / 3];
            if rows.iter().all(|yy| w.walk_blocked(cx, *yy)) {
                return side;
            }
        }
        0
    }

    pub fn pos(&self) -> Vec2 {
        self.m.pos
    }
    pub fn chest(&self) -> Vec2 {
        self.m.pos - vec2(0.0, PH as f32 * 0.62)
    }
    pub fn head(&self) -> Vec2 {
        self.m.pos - vec2(0.0, PH as f32 * 0.9)
    }
    pub fn hand(&self) -> Vec2 {
        self.chest() + self.aim * 14.0
    }
    pub fn alive(&self) -> bool {
        !matches!(self.state, PState::Dead { .. })
    }
    pub fn speed(&self) -> f32 {
        self.m.vel.length()
    }
    pub fn ramming(&self) -> bool {
        self.dash_t > 0.0 || matches!(self.state, PState::Knocked { .. }) || (self.speed() > RAM_SPEED && (self.sprint || self.boosting))
    }
    /// Busy with something that stops new attacks.
    pub fn busy(&self) -> bool {
        !matches!(self.state, PState::Free | PState::Punch { .. })
    }

    /// Starving (< 20) blows land softer; gorged (> 75) they land harder.
    pub fn hunger_power(&self) -> f32 {
        if self.biomass < 20.0 {
            0.8
        } else if self.biomass > 75.0 {
            1.12
        } else {
            1.0
        }
    }

    pub fn starving(&self) -> bool {
        self.biomass < 20.0
    }

    pub fn feed(&mut self, k: f32) {
        self.biomass = (self.biomass + k).min(100.0);
    }

    /// Take a hit. Returns true if it landed.
    pub fn hurt(&mut self, dmg: f32, knock: Vec2) -> bool {
        if self.iframes > 0.0 || !self.alive() || matches!(self.state, PState::Absorb { .. } | PState::Clash) {
            return false;
        }
        if self.ward {
            self.ward = false;
            self.warded = true;
            self.since_hurt = 0.0;
            return false;
        }
        self.hp -= dmg * self.dmg_taken / self.mods.armour;
        self.since_hurt = 0.0;
        self.hit_flash = 0.12;
        if knock.length() > 420.0 {
            self.state = PState::Knocked { t: 0.55 };
            self.m.vel = knock;
            self.flying = false;
            self.drop_held();
        } else {
            self.m.vel += knock * 0.5;
        }
        true
    }

    pub fn drop_held(&mut self) {
        if self.held != Held::None {
            self.throw_req = false;
            self.held = Held::None;
        }
    }

    pub fn step(&mut self, w: &mut World, inp: &Input, dt: f32, strikes: &mut Vec<Strike>, cues: &mut Vec<Cue>) {
        let pw = self.mods.power * self.hunger_power();
        self.boomed = false;
        self.super_hit = None;
        self.swing_t = (self.swing_t - dt).max(0.0);
        self.aim_pt = inp.aim;
        let to_aim = inp.aim - self.chest();
        if to_aim.length() > 2.0 {
            self.aim = to_aim.normalize();
        }
        self.iframes = (self.iframes - dt).max(0.0);
        self.hit_flash = (self.hit_flash - dt).max(0.0);
        self.dash_cool = (self.dash_cool - dt).max(0.0);
        self.since_hurt += dt;
        self.land_k *= (1.0 - dt * 9.0).max(0.0);
        self.combo_t -= dt;
        self.punch_buf -= dt;
        self.jump_buf -= dt;
        if self.combo_t <= 0.0 {
            self.combo = 0;
        }
        // Hunger: the body burns biomass, faster when it shows what it is.
        if self.alive() {
            let burn = if self.disguised { 0.12 } else { 0.4 } + if self.flying { 0.35 } else { 0.0 } + if self.sprint { 0.15 } else { 0.0 };
            self.biomass = (self.biomass - burn * self.hunger_k * self.mods.hunger * dt).max(0.0);
            if self.biomass <= 0.0 {
                self.hp -= 3.0 * dt;
                if self.hp <= 0.0 {
                    self.hp = 0.0;
                    self.state = PState::Dead { t: 0.0 };
                }
            }
        }
        // Regeneration and energy (none while starving; more when gorged).
        let fed = if self.starving() { 0.0 } else if self.biomass > 75.0 { 1.6 } else { 1.0 };
        if self.since_hurt > 3.5 && self.alive() {
            self.hp = (self.hp + dt * 10.0 * self.mods.regen * fed).min(self.max_hp);
        }
        self.energy_delay = (self.energy_delay - dt).max(0.0);
        if self.energy_delay <= 0.0 {
            self.energy = (self.energy + dt * 8.0 * self.mods.energy_regen * fed.max(0.4)).min(100.0);
        }
        // A net holds you until you tear out of it.
        if self.net > 0.0 {
            self.net -= dt * 0.25;
            // With hold-to-mash on, holding a button tears at it about eight times a second.
            self.mash_k += dt;
            let held = self.qte_hold && (inp.punch_h || inp.jump_h || inp.dash_h) && self.mash_k > 0.12;
            if held {
                self.mash_k = 0.0;
            }
            if inp.punch_p || inp.jump_p || inp.dash_p || held {
                self.net -= 0.22;
            }
            self.flying = false;
            self.m.vel.x = 0.0;
        }
        let caught;
        let inp = if self.net > 0.0 {
            caught = Input { aim: inp.aim, ..Default::default() };
            &caught
        } else {
            inp
        };
        if inp.jump_p {
            self.jump_buf = BUFFER;
        }
        if inp.punch_p {
            self.punch_buf = 0.14;
        }
        if inp.punch_h {
            self.punch_hold += dt;
        } else {
            self.punch_hold = 0.0;
        }
        let axis = inp.axis();
        self.m.drop = inp.down && !self.flying;
        self.m.climb = (inp.up || inp.jump_h) && !self.flying;
        let speed_k = self.mods.speed;
        let was_ground = self.m.on_ground;
        let mut ram: Option<Ram> = None;

        // ---- state machine
        let mut control = 1.0;
        match self.state {
            PState::Dead { t } => {
                self.state = PState::Dead { t: t + dt };
                self.m.vel.x *= 0.9;
                self.m.vel.y = (self.m.vel.y + GRAV * w.grav_at(self.m.pos.y - 10.0) * dt).min(FALL_MAX);
                self.m.step(w, dt, None);
                return;
            }
            PState::Knocked { t } => {
                control = 0.0;
                let t = t - dt;
                self.m.vel.y = (self.m.vel.y + GRAV * 0.7 * w.grav_at(self.m.pos.y - 10.0) * dt).min(FALL_MAX);
                self.m.vel.x *= 1.0 - dt * 0.8;
                if self.speed() > 300.0 {
                    ram = Some(Ram { power: 120.0 + self.speed() * 0.25, radius: 14.0 });
                }
                self.state = if t <= 0.0 && self.m.on_ground { PState::Stun { t: 0.18 } } else { PState::Knocked { t: t.max(-1.0) } };
            }
            PState::Stun { t } => {
                control = 0.0;
                self.m.vel.x *= 0.8;
                self.state = if t - dt <= 0.0 { PState::Free } else { PState::Stun { t: t - dt } };
            }
            PState::Clash | PState::Absorb { .. } => {
                control = 0.0;
                self.m.vel *= 0.85;
                if let PState::Absorb { t } = self.state {
                    self.state = if t - dt <= 0.0 { PState::Free } else { PState::Absorb { t: t - dt } };
                }
            }
            PState::Harvest { t } => {
                control = 0.0;
                self.m.vel.x *= 0.8;
                self.state = if t - dt <= 0.0 { PState::Free } else { PState::Harvest { t: t - dt } };
            }
            PState::Charge { t } => {
                control = 0.35;
                let t = t + dt * self.mods.charge;
                if !inp.punch_h {
                    let k = ((t - 0.0) / 0.8).clamp(0.0, 1.0);
                    self.state = PState::Smash { t: 0.0, k, dir: self.aim, hit: false };
                    self.m.vel += self.aim * (380.0 + 260.0 * k);
                    if self.m.on_ground && self.aim.y > 0.0 {
                        self.m.vel.y = 0.0;
                    }
                    cues.push(Cue::Whoosh(self.chest()));
                } else {
                    self.state = PState::Charge { t: t.min(1.5) };
                    self.facing = self.aim.x.signum();
                }
            }
            PState::Smash { t, k, dir, hit } => {
                control = 0.2;
                let t = t + dt;
                let mut hit = hit;
                if !hit && t >= 0.06 {
                    hit = true;
                    let reach = 40.0 + 110.0 * k;
                    let base = self.chest() + dir * 10.0;
                    let n = (reach / 9.0) as i32;
                    for i in 0..=n {
                        let f = i as f32 / n as f32;
                        let at = base + dir * reach * f;
                        strikes.push(Strike {
                            at,
                            dir,
                            r: 18.0 + 14.0 * k,
                            cell_r: (12.0 + 16.0 * k) * (1.0 - f * 0.45),
                            cell_p: (230.0 + 380.0 * k) * pw * (1.0 - f * 0.35),
                            dmg: if i == 0 { (60.0 + 160.0 * k) * pw } else { 0.0 },
                            imp: if i == 0 { (1300.0 + 1300.0 * k) * pw } else { 0.0 },
                            lift: 250.0,
                            kind: SK::Smash,
                            radial: false,
                        });
                    }
                    self.m.vel *= 0.4;
                }
                self.state = if t > 0.32 { PState::Free } else { PState::Smash { t, k, dir, hit } };
            }
            PState::Dive => {
                control = 0.2;
                self.m.vel.y = self.m.vel.y.max(1150.0);
                self.m.vel.x *= 0.9;
                ram = Some(Ram { power: 160.0 * pw, radius: 10.0 });
            }
            PState::Punch { t, kind, hit, dir } => {
                let (dur, active) = match kind {
                    0 => (0.15, 0.05),
                    1 => (0.17, 0.06),
                    _ => (0.30, 0.11),
                };
                control = if kind == 2 { 0.3 } else { 0.75 };
                let t = t + dt * self.quick;
                let mut hit = hit;
                if !hit && t >= active {
                    hit = true;
                    let (reach, r, cr, cp, dmg, imp, lift, sk) = match kind {
                        0 => (18.0, 11.0, 5.0, 75.0, 14.0, 360.0, 60.0, SK::Jab),
                        1 => (20.0, 12.0, 6.5, 95.0, 20.0, 480.0, 90.0, SK::Cross),
                        _ => (24.0, 16.0, 10.0, 170.0, 48.0, 1150.0, 320.0, SK::Hay),
                    };
                    // Past the barrier, all that speed goes into the fist.
                    let sup = if self.super_punch { 1.0 } else { 0.0 };
                    let at = self.chest() + dir * reach;
                    strikes.push(Strike {
                        at,
                        dir,
                        r: r + 10.0 * sup,
                        cell_r: cr * (1.0 + 1.2 * sup),
                        cell_p: cp * pw * (1.0 + 1.5 * sup),
                        dmg: dmg * pw * (1.0 + 3.0 * sup) + 60.0 * sup,
                        imp: imp * pw.sqrt() * (1.0 + 1.5 * sup) + 600.0 * sup,
                        lift,
                        kind: if sup > 0.0 { SK::Hay } else { sk },
                        radial: false,
                    });
                    if self.super_punch {
                        self.super_hit = Some((at, 1.0));
                        self.super_punch = false;
                        self.supersonic = false;
                        self.boom_t = 0.0;
                        self.m.vel *= 0.3;
                    }
                    if kind == 2 {
                        self.m.vel += dir * 240.0;
                    } else {
                        self.m.vel += dir * 60.0;
                    }
                }
                if t >= dur {
                    // Held past the jab: wind up a smash.
                    if inp.punch_h && self.punch_hold > 0.2 && self.held == Held::None {
                        self.state = PState::Charge { t: 0.0 };
                    } else {
                        self.state = PState::Free;
                    }
                } else {
                    self.state = PState::Punch { t, kind, hit, dir };
                    // Chain: a buffered press during the back half starts the next.
                    if hit && t > dur * 0.55 && self.punch_buf > 0.0 && kind < 2 {
                        self.punch_buf = 0.0;
                        self.start_punch(kind + 1, cues);
                    }
                }
            }
            PState::Free => {}
        }

        // ---- actions from Free
        if self.state == PState::Free && self.alive() {
            if self.held != Held::None {
                self.hold_t += dt;
                // A body or a post: LMB swings it, RMB throws it. A car: either throws.
                let swingable = matches!(self.held, Held::Person(_) | Held::Club { .. } | Held::Arm { .. });
                if inp.punch_p && swingable {
                    self.swing_req = true;
                } else if inp.punch_p || inp.grab_p {
                    self.throw_req = true;
                } else if inp.use_p {
                    self.harvest_req = true;
                } else if inp.slam_p {
                    self.slam_held_req = true;
                }
            } else {
                self.hold_t = 0.0;
                if self.punch_buf > 0.0 {
                    self.punch_buf = 0.0;
                    let k = if self.combo_t > 0.0 { (self.combo + 1).min(2) } else { 0 };
                    self.start_punch(k, cues);
                } else if inp.punch_h && self.punch_hold > 0.2 {
                    self.state = PState::Charge { t: 0.0 };
                } else if inp.grab_p {
                    self.grab_req = true;
                }
            }
            if inp.slam_p && self.held == Held::None {
                if !self.m.on_ground {
                    self.state = PState::Dive;
                    self.super_dive = self.supersonic;
                    self.flying = false;
                    self.wall_dive = self.kick_t < 0.8 || self.run_t < 0.5;
                    cues.push(Cue::Whoosh(self.chest()));
                } else {
                    strikes.push(Strike { at: self.m.pos, dir: vec2(0.0, 1.0), r: 70.0, cell_r: 9.0, cell_p: 150.0 * pw, dmg: 18.0 * pw, imp: 650.0, lift: 400.0, kind: SK::Stomp, radial: true });
                    self.land_k = 0.6;
                }
            }
        }

        // ---- movement
        let disg = self.disguised;
        let run = if disg { 72.0 } else { RUN * speed_k };
        if inp.dash_p && !disg && self.dash_cool <= 0.0 && control > 0.5 {
            let d = if axis.length() > 0.1 { axis.normalize() } else { vec2(self.facing, 0.0) };
            let d = if self.m.on_ground && d.y > 0.0 { vec2(d.x.signum().max(if d.x == 0.0 { self.facing } else { -1.0 }), 0.0) } else { d };
            self.dash_dir = d.normalize_or(vec2(self.facing, 0.0));
            self.dash_t = DASH_T;
            self.dash_cool = 0.32 / self.mods.reflex;
            self.iframes = DASH_T + 0.04;
            cues.push(Cue::Whoosh(self.chest()));
        }
        self.sprint = inp.dash_h && !disg && self.m.on_ground && axis.x != 0.0 && control > 0.5;
        // Boosting burns force; empty, you just fly.
        self.boosting = inp.dash_h && self.flying && !disg && self.energy > 1.0;
        if self.boosting {
            self.energy = (self.energy - dt * BOOST_DRAIN).max(0.0);
            self.energy_delay = self.energy_delay.max(0.5);
        }
        self.ram_slow = (self.ram_slow - dt).max(0.0);
        if self.dash_t > 0.0 {
            self.dash_t -= dt;
            self.m.vel = self.dash_dir * DASH_V * speed_k;
            ram = Some(Ram { power: 150.0 * pw, radius: 13.0 });
            if self.dash_t <= 0.0 {
                self.m.vel *= 0.55;
            }
        } else if self.flying && control > 0.0 {
            let tgt_speed = if self.boosting { BOOST * speed_k } else { FLY_MAX * speed_k };
            let mut a = axis;
            if inp.jump_h {
                a.y -= 1.0;
            }
            let a = a.normalize_or_zero();
            // Just after ploughing through something you can't push on at full strength.
            let acc = if self.boosting { 2600.0 } else { 1700.0 } * if self.ram_slow > 0.0 { 0.12 } else { 1.0 };
            let want = a * tgt_speed;
            let dv = want - self.m.vel;
            let step = (acc * dt * control).min(dv.length());
            self.m.vel += dv.normalize_or_zero() * step;
            if a == Vec2::ZERO {
                self.m.vel *= 1.0 - dt * 3.0;
                self.m.vel.y += ((self.phase * 0.12).sin() * 8.0) * dt;
            }
            if self.boosting && self.speed() > RAM_SPEED {
                ram = Some(Ram { power: (170.0 + self.speed() * 0.12) * pw, radius: 15.0 });
            }
            if self.m.vel.x.abs() > 20.0 {
                self.facing = self.m.vel.x.signum();
            }
        } else if control > 0.0 {
            let max = if self.sprint { SPRINT * speed_k } else { run };
            let want = axis.x * max;
            let ground = self.m.on_ground;
            let acc = if ground {
                if want.abs() > 1.0 && want.signum() == self.m.vel.x.signum() || self.m.vel.x.abs() < 1.0 {
                    if self.sprint { 1500.0 } else { 2600.0 }
                } else {
                    3400.0
                }
            } else {
                1500.0
            } * control;
            let dv = want - self.m.vel.x;
            // Momentum over the run speed bleeds off gently (a sprint carries).
            let acc = if want.abs() < 1.0 && self.m.vel.x.abs() > max && ground { acc * 0.6 } else { acc };
            self.m.vel.x += dv.clamp(-acc * dt, acc * dt);
            if axis.x != 0.0 && !matches!(self.state, PState::Punch { .. } | PState::Charge { .. } | PState::Smash { .. }) {
                self.facing = axis.x.signum();
            }
            if self.sprint && self.speed() > RAM_SPEED {
                ram = Some(Ram { power: 135.0 * pw, radius: 14.0 });
            }
        }
        // Gravity and jumping.
        if !self.flying && self.dash_t <= 0.0 && !matches!(self.state, PState::Knocked { .. } | PState::Dead { .. }) {
            if self.m.on_ground {
                self.coyote = COYOTE;
            } else {
                self.coyote -= dt;
            }
            let can_jump = control > 0.3 && (self.m.on_ground || self.coyote > 0.0);
            if self.jump_buf > 0.0 && can_jump {
                self.jump_buf = 0.0;
                self.coyote = 0.0;
                let v = if disg { 330.0 } else if self.sprint { JUMP_V * 1.1 } else { JUMP_V };
                self.m.vel.y = -v * speed_k.sqrt();
                self.jump_cut = false;
                self.land_k = -0.5;
                self.m.on_ground = false;
            } else if inp.jump_p && !self.m.on_ground && self.coyote <= 0.0 && !disg && control > 0.3 && self.state != PState::Dive && self.wall_side(w) != 0 {
                // Kick off the wall.
                let side = self.wall_side(w) as f32;
                self.m.vel = vec2(-side * 360.0, -JUMP_V * 0.9 * speed_k.sqrt());
                self.facing = -side;
                self.kick_t = 0.0;
                self.wall_run = 0.0;
                self.flying = false;
                self.jump_cut = true;
                let at = self.chest() + vec2(side * 8.0, 0.0);
                w.crack(at, vec2(-side, 0.0), 120.0);
                cues.push(Cue::Kick(at));
            } else if inp.jump_p && !self.m.on_ground && self.coyote <= 0.0 && !disg && control > 0.3 && self.state != PState::Dive {
                // Take off.
                self.flying = true;
                self.m.vel.y = self.m.vel.y.min(-80.0);
                cues.push(Cue::Whoosh(self.chest()));
            }
            let mut g = GRAV * w.grav_at(self.m.pos.y - 10.0);
            if self.m.vel.y.abs() < 90.0 && inp.jump_h {
                g *= 0.5;
            }
            if !inp.jump_h && self.m.vel.y < 0.0 && !self.jump_cut && !matches!(self.state, PState::Knocked { .. }) {
                self.m.vel.y *= 0.5;
                self.jump_cut = true;
            }
            if inp.down && self.m.vel.y > 0.0 {
                g *= 1.6;
            }
            if !matches!(self.state, PState::Dive) {
                self.m.vel.y = (self.m.vel.y + g * dt).min(FALL_MAX);
            }
            // Run up a wall: in the air, pushing into it with jump held.
            if self.m.on_ground {
                self.wall_run = WALL_RUN;
            } else if inp.jump_h && !disg && self.wall_run > 0.0 && self.state == PState::Free {
                let side = self.wall_side(w) as f32;
                if side != 0.0 && axis.x * side > 0.0 {
                    self.wall_run -= dt;
                    self.run_t = 0.0;
                    self.m.vel.y = -300.0 * speed_k.sqrt();
                    self.facing = side;
                    self.phase += dt * 14.0;
                }
            }
        }
        self.kick_t += dt;
        self.run_t += dt;
        if !self.m.on_ground && self.m.vel.y > 0.0 {
            self.peak_fall = self.peak_fall.max(self.m.vel.y);
        }

        // With no force left you can't plough through anything: you hit it.
        let ram = if self.energy < 1.0 && self.dash_t <= 0.0 { None } else { ram };
        let out = self.m.step(w, dt, ram);
        if out.rammed > 0 {
            self.energy = (self.energy - out.rammed as f32 * RAM_DRAIN).max(0.0);
            if out.rammed > 30 {
                self.ram_slow = 0.18;
            }
            if let Some(at) = out.ram_at {
                cues.push(Cue::Smash(at, (out.rammed as f32 / 80.0).min(1.0)));
                strikes.push(Strike { at, dir: self.m.vel.normalize_or_zero(), r: 16.0, cell_r: 0.0, cell_p: 0.0, dmg: 30.0 * pw, imp: self.speed() * 1.3, lift: 150.0, kind: SK::Ram, radial: false });
            }
        }
        if let PState::Knocked { .. } = self.state {
            if let Some((_, sp)) = out.wall {
                if sp > 250.0 {
                    let at = self.chest() + vec2(self.facing, 0.0) * 6.0;
                    w.crack(at, vec2(-self.facing, 0.0), sp * 0.3);
                    cues.push(Cue::Slam(at));
                    self.hurt_raw(sp * 0.02);
                    self.state = PState::Stun { t: 0.35 };
                }
            }
        }
        if let Some(v) = out.landed {
            self.flying = false;
            if self.state == PState::Dive || v > 700.0 {
                let k = ((v - 500.0) / 600.0).clamp(0.2, 1.0);
                let dive = self.state == PState::Dive;
                let off_wall = dive && self.wall_dive;
                let k = if off_wall { 1.15 } else if dive { k.max(0.6) } else { k };
                // A dive from past the barrier: a crater.
                let k = if dive && self.super_dive { 1.6 } else { k };
                if dive && self.super_dive {
                    self.super_hit = Some((self.m.pos, 1.5));
                    self.super_dive = false;
                    self.supersonic = false;
                    self.boom_t = 0.0;
                }
                strikes.push(Strike {
                    at: self.m.pos,
                    dir: vec2(0.0, 1.0),
                    r: 60.0 + 110.0 * k,
                    cell_r: 10.0 + 18.0 * k,
                    cell_p: (190.0 + 230.0 * k) * pw,
                    dmg: (30.0 + 50.0 * k) * pw,
                    imp: 700.0 + 800.0 * k,
                    lift: 500.0,
                    kind: if off_wall { SK::WallRun } else if dive { SK::Slam } else { SK::Land },
                    radial: true,
                });
                self.land_k = 1.0;
                if dive {
                    self.state = PState::Stun { t: 0.12 };
                }
                self.wall_dive = false;
            } else if v > 200.0 {
                self.land_k = (v / 900.0).min(0.6);
                cues.push(Cue::Land(self.m.pos, v / 900.0));
            }
            self.peak_fall = 0.0;
        }
        if self.flying && self.m.on_ground && self.m.vel.y >= 0.0 && (inp.down || axis.y > 0.0) {
            self.flying = false;
        }
        if out.ceiling.is_some() && self.flying {
            self.m.vel.y = 0.0;
        }
        let _ = was_ground;
        // Animation clock.
        let sp = self.m.vel.x.abs();
        self.phase += dt * (sp * 0.06 + 1.0);
        // The sound barrier: a sustained fast flight breaks it, with a boom. It holds while you
        // stay fast (or dive, or swing), and lets go a moment after you slow.
        let fast = self.flying && self.speed() > SUPER_SPEED;
        if fast {
            self.boom_t += dt;
        } else {
            self.boom_t = (self.boom_t - dt * 2.0).max(0.0);
        }
        if !self.supersonic && self.boom_t >= BOOM_T && self.alive() {
            self.supersonic = true;
            self.boomed = true;
        }
        if self.supersonic {
            if fast || self.state == PState::Dive || self.super_punch {
                self.super_grace = 0.35;
            } else {
                self.super_grace -= dt;
                if self.super_grace <= 0.0 {
                    self.supersonic = false;
                    self.boom_t = 0.0;
                }
            }
        }
        if !self.alive() {
            self.supersonic = false;
        }
        // Afterimages when fast.
        if self.speed() > RAM_SPEED || self.dash_t > 0.0 {
            self.trail.push((self.m.pos, 0.18));
        }
        for t in self.trail.iter_mut() {
            t.1 -= dt;
        }
        self.trail.retain(|t| t.1 > 0.0);
        if self.hp <= 0.0 && self.alive() {
            self.state = PState::Dead { t: 0.0 };
            self.flying = false;
            self.drop_held();
        }
    }

    pub fn hurt_raw(&mut self, dmg: f32) {
        self.hp -= dmg / self.mods.armour;
        self.since_hurt = 0.0;
    }

    fn start_punch(&mut self, kind: u8, cues: &mut Vec<Cue>) {
        self.super_punch = self.supersonic;
        self.state = PState::Punch { t: 0.0, kind, hit: false, dir: self.aim };
        self.combo = kind;
        self.combo_t = 0.45;
        self.facing = if self.aim.x.abs() > 0.05 { self.aim.x.signum() } else { self.facing };
        cues.push(Cue::Whoosh(self.chest()));
    }
}
