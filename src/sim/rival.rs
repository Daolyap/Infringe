//! The supes. Each fights differently and each has a move that becomes a quick-time event:
//! the Paragon's grapple, Bulwark's bear hug, Blitz's rush, Lumen's laser. Beat one down and it
//! kneels, broken: absorb it (E) to take its power.

use super::mover::{Mover, Ram};
use super::world::World;
use super::Cue;
use crate::rng::Rng;
use macroquad::math::{vec2, Vec2};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Serialize, Deserialize)]
pub enum RKind {
    Paragon,
    Bulwark,
    Blitz,
    Lumen,
    Prime,
    /// DECON power armour: not a supe, a machine built to hunt you. Break it and gut the pilot.
    Warden,
    /// Director Ines Hale of DECON, in the prototype suit. The last fight before the Prime.
    Hale,
    /// Gravity: pins you to the street, floats cars.
    Gravitas,
    /// Saint Static: an electric TV evangelist.
    Static,
    /// Riptide: the coast's hydrokinetic lifeguard.
    Riptide,
    /// Sir Regal: invulnerable by inheritance.
    Regal,
    /// Pontifex: haloed, flying, holy fire.
    Pontifex,
    /// J-RV7XBH, in a body grown in the ship's tanks: the last fight if you turn on it.
    Handler,
}

impl RKind {
    pub const ALL: [RKind; 10] = [RKind::Paragon, RKind::Bulwark, RKind::Blitz, RKind::Lumen, RKind::Gravitas, RKind::Static, RKind::Riptide, RKind::Regal, RKind::Pontifex, RKind::Prime];
    /// The supes whose power you can take, in the order the powers are numbered.
    pub const POWERS: [RKind; 9] = [RKind::Paragon, RKind::Bulwark, RKind::Blitz, RKind::Lumen, RKind::Gravitas, RKind::Static, RKind::Riptide, RKind::Regal, RKind::Pontifex];
    /// Index into `POWERS` (for upgrade tiers), if this supe gives a power.
    pub fn slot(self) -> Option<usize> {
        Self::POWERS.iter().position(|k| *k == self)
    }
    pub fn id(self) -> &'static str {
        match self {
            RKind::Paragon => "paragon",
            RKind::Bulwark => "bulwark",
            RKind::Blitz => "blitz",
            RKind::Lumen => "lumen",
            RKind::Prime => "prime",
            RKind::Warden => "warden",
            RKind::Hale => "hale",
            RKind::Handler => "handler",
            RKind::Gravitas => "gravitas",
            RKind::Static => "static",
            RKind::Riptide => "riptide",
            RKind::Regal => "regal",
            RKind::Pontifex => "pontifex",
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            RKind::Paragon => "THE PARAGON",
            RKind::Bulwark => "BULWARK",
            RKind::Blitz => "BLITZ",
            RKind::Lumen => "LUMEN",
            RKind::Prime => "THE PRIME",
            RKind::Warden => "DECON WARDEN",
            RKind::Hale => "DIRECTOR HALE",
            RKind::Handler => "J-RV7XBH",
            RKind::Gravitas => "GRAVITAS",
            RKind::Static => "SAINT STATIC",
            RKind::Riptide => "RIPTIDE",
            RKind::Regal => "SIR REGAL",
            RKind::Pontifex => "PONTIFEX",
        }
    }
    pub fn tagline(self) -> &'static str {
        match self {
            RKind::Paragon => "The DEP's golden boy. Flies. Grapples.",
            RKind::Bulwark => "Nothing breaks his skin. Stagger him first.",
            RKind::Blitz => "Faster than you. Read the rush.",
            RKind::Lumen => "Light-sculptor, influencer. Close the distance.",
            RKind::Prime => "The strongest of them. Never seen. Until now.",
            RKind::Warden => "Power armour built to bring you in.",
            RKind::Hale => "DECON's prototype suit, and the woman who built it.",
            RKind::Handler => "Your maker, in a body it grew for this. Everything you can do, it can.",
            RKind::Gravitas => "Physicist, DEP poster boy. Pins you flat. Mash to stand.",
            RKind::Static => "Televangelist. Jump clear when the sky lights up.",
            RKind::Riptide => "Lifeguard of the Front. Jump the wave.",
            RKind::Regal => "Invulnerable by birth. Slam him into walls; throw things.",
            RKind::Pontifex => "Holy fire from above. Dash out from under it.",
        }
    }
    pub fn max_hp(self) -> f32 {
        match self {
            RKind::Paragon => 1000.0,
            RKind::Bulwark => 1300.0,
            RKind::Blitz => 650.0,
            RKind::Lumen => 750.0,
            RKind::Prime => 2600.0,
            RKind::Warden => 520.0,
            RKind::Hale => 1100.0,
            RKind::Handler => 1500.0,
            RKind::Gravitas => 900.0,
            RKind::Static => 800.0,
            RKind::Riptide => 950.0,
            RKind::Regal => 1200.0,
            RKind::Pontifex => 850.0,
        }
    }
    /// (suit, accent, skin)
    pub fn colors(self) -> (u32, u32, u32) {
        match self {
            RKind::Paragon => (0x1e3c8c, 0xd8b040, 0xe8c0a0),
            RKind::Bulwark => (0x5a5e66, 0xb04a2a, 0x9aa0a8),
            RKind::Blitz => (0xc83a1a, 0xf0e040, 0xd8a888),
            RKind::Lumen => (0xf0f0f6, 0x40d8f0, 0xf0d0c0),
            RKind::Prime => (0x18181c, 0xe0e0e8, 0xd0b8a8),
            RKind::Warden => (0x3a4048, 0xd06020, 0x22262a),
            RKind::Hale => (0xdcdce2, 0x101418, 0xd8c0b0),
            RKind::Handler => (0x1a2a28, 0x40e0c8, 0x0a0e10),
            RKind::Gravitas => (0x2a1e4a, 0xa070ff, 0xd8b8a0),
            RKind::Static => (0xe8e0c8, 0x60a0ff, 0xe8c8b0),
            RKind::Riptide => (0xd03030, 0xf0f0f0, 0xb08060),
            RKind::Regal => (0x5a1a3a, 0xe0c050, 0xf0d0c0),
            RKind::Pontifex => (0xf4f0e4, 0xffb030, 0xd0a888),
        }
    }
    pub fn max_poise(self) -> f32 {
        match self {
            RKind::Paragon => 70.0,
            RKind::Bulwark => 140.0,
            RKind::Blitz => 40.0,
            RKind::Lumen => 45.0,
            RKind::Prime => 160.0,
            RKind::Warden => 110.0,
            RKind::Hale => 170.0,
            RKind::Handler => 190.0,
            RKind::Gravitas => 60.0,
            RKind::Static => 50.0,
            RKind::Riptide => 80.0,
            RKind::Regal => 150.0,
            RKind::Pontifex => 55.0,
        }
    }
    pub fn flies(self) -> bool {
        matches!(self, RKind::Paragon | RKind::Lumen | RKind::Prime | RKind::Gravitas | RKind::Pontifex | RKind::Handler)
    }
    /// What the power does and what it's for, in a sentence or two (the POWERS screen, the
    /// absorb banner and the card when you switch to it).
    pub fn power_desc(self) -> &'static str {
        match self {
            RKind::Paragon => "A blast of sound around you, through walls and in the air: everyone in reach is thrown down and drops their gun, heads burst up close, glass goes, cars stall, helicopters spin out, and a supe's wind-up is broken.",
            RKind::Bulwark => "Two fault lines run out along the ground: they throw crowds and cars into the air at range and crack the foundations of whatever they pass under.",
            RKind::Blitz => "The world slows to a crawl and you don't. Line up throws, dodge a supe's move, or take a whole squad apart before they can fire.",
            RKind::Lumen => "Hold the button: a beam from your eyes that cuts through people, walls and aircraft. It heats as it burns; let it overheat and it locks until it cools.",
            RKind::Gravitas => "A well where you aim: everything loose in it rises, then comes down hard. Bodies, cars, rubble.",
            RKind::Static => "Lightning jumps from you to the nearest target and on to the next. Anyone wet (in rain, in water, after an Undertow) takes double and passes it further.",
            RKind::Riptide => "A wave runs ahead of you and floods the street: it knocks everyone down, puts out fires, and soaks them for Chain Lightning.",
            RKind::Regal => "Untouchable for a few seconds: bullets, beams and blows do nothing to you, and your own blows land harder.",
            RKind::Pontifex => "A cone of holy fire where you aim: people in it burn and run, and the fire spreads through anything that will catch.",
            RKind::Prime => "Everything.",
            RKind::Warden | RKind::Hale | RKind::Handler => "Not a power: food.",
        }
    }

    pub fn power(self) -> &'static str {
        match self {
            RKind::Paragon => "SONIC CLAP",
            RKind::Bulwark => "QUAKE",
            RKind::Blitz => "TIME BEND",
            RKind::Lumen => "LANCE",
            RKind::Prime => "ALL OF IT",
            RKind::Gravitas => "GRAVITY WELL",
            RKind::Static => "CHAIN LIGHTNING",
            RKind::Riptide => "UNDERTOW",
            RKind::Regal => "DIVINE RIGHT",
            RKind::Pontifex => "HOLY FIRE",
            RKind::Warden | RKind::Hale | RKind::Handler => "BIOMASS",
        }
    }
    pub fn from_str(s: &str) -> Option<RKind> {
        match s {
            "paragon" => Some(RKind::Paragon),
            "bulwark" => Some(RKind::Bulwark),
            "blitz" => Some(RKind::Blitz),
            "lumen" => Some(RKind::Lumen),
            "prime" => Some(RKind::Prime),
            "warden" => Some(RKind::Warden),
            "hale" => Some(RKind::Hale),
            "handler" => Some(RKind::Handler),
            "gravitas" => Some(RKind::Gravitas),
            "static" => Some(RKind::Static),
            "riptide" => Some(RKind::Riptide),
            "regal" => Some(RKind::Regal),
            "pontifex" => Some(RKind::Pontifex),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Move {
    Combo,
    Haymaker,
    Charge,
    Grab,
    Pound,
    Rush,
    Bolt,
    Laser,
    /// The answer to mashing: a flash of warning, then a burst that throws you off.
    Counter,
    /// Gravitas: pins you to the ground (mash to stand).
    Pin,
    /// Saint Static: the sky lights up, then the bolt (jump clear).
    Smite,
    /// Riptide: a wave rolls down the street (jump it).
    Surge,
    /// Sir Regal: calls the guard.
    Decree,
    /// Pontifex: fire rains down where you stand (dash clear).
    Rain,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum RState {
    Arrive { t: f32 },
    Idle { t: f32 },
    Windup { t: f32, mv: Move },
    Act { t: f32, mv: Move, n: u8 },
    Recover { t: f32 },
    Knocked { t: f32 },
    Broken,
    Absorbed,
    Dead,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum QKey {
    Punch,
    Jump,
    Dash,
    Left,
    Right,
}

impl QKey {
    pub fn label(self) -> &'static str {
        match self {
            QKey::Punch => "LMB",
            QKey::Jump => "SPACE",
            QKey::Dash => "SHIFT",
            QKey::Left => "A",
            QKey::Right => "D",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum QteKind {
    Mash { need: u32, got: u32 },
    Press { key: QKey },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum QteWhat {
    Grapple,
    Hug,
    Rush,
    Laser,
    Absorb,
    Pin,
    Smite,
    Surge,
    Rain,
}

#[derive(Clone, Copy, Debug)]
pub struct Qte {
    pub kind: QteKind,
    pub what: QteWhat,
    pub t: f32,
    pub total: f32,
    pub rival: usize,
    pub result: Option<bool>,
    pub shown: f32,
}

#[derive(Clone, Copy, Debug)]
pub enum ROut {
    /// Hit the player.
    Hit { dmg: f32, knock: Vec2, at: Vec2 },
    Qte(Qte),
    Bolt { from: Vec2, dir: Vec2 },
    Laser { from: Vec2, a0: f32, a1: f32, dur: f32 },
    Shock { at: Vec2, r: f32 },
    Say(&'static str),
    /// Sir Regal's guard: armed men drop in beside him.
    Summon { at: Vec2, n: u32 },
    /// Water floods from here, rolling toward `dir`.
    Flood { at: Vec2, dir: f32 },
    /// Holy fire falls on a spot.
    Fire { at: Vec2 },
}

#[derive(Clone)]
pub struct Rival {
    pub kind: RKind,
    pub m: Mover,
    pub hp: f32,
    pub max_hp: f32,
    pub state: RState,
    pub facing: f32,
    pub special_t: f32,
    pub hit_flash: f32,
    pub stagger: f32,
    pub phase: f32,
    pub gone: bool,
    pub idx: usize,
    pub taunted: bool,
    pub rush_dir: f32,
    pub phase2: bool,
    /// Poise: blows wear it down; only when it breaks does the supe stagger. It refills when left alone.
    pub poise: f32,
    pub max_poise: f32,
    /// How hard you've been hitting lately (a leaky count of blows); too much draws a counter.
    pub pressure: f32,
    /// Time since the last blow landed.
    pub since_hit: f32,
    /// Strength: grows with every supe you've absorbed.
    pub pow: f32,
    /// Guard up after a stagger: poise can't be broken again until it runs out.
    pub guard_t: f32,
    /// Waiting somewhere (a rooftop) until you come close to this spot.
    pub dormant: Option<Vec2>,
    /// On a cutscene stage: no prompts over its head.
    pub quiet: bool,
}

impl Rival {
    pub fn new(kind: RKind, at: Vec2, idx: usize) -> Rival {
        let (hw, h) = match kind {
            RKind::Bulwark => (9, 46),
            _ => (6, 40),
        };
        let mut m = Mover::new(at, hw, h);
        if kind.flies() {
            m.pos.y -= 260.0;
        } else {
            m.pos.y -= 300.0;
        }
        Rival {
            kind,
            m,
            hp: kind.max_hp(),
            max_hp: kind.max_hp(),
            state: RState::Arrive { t: 0.0 },
            facing: -1.0,
            special_t: 4.0,
            hit_flash: 0.0,
            stagger: 0.0,
            phase: 0.0,
            gone: false,
            idx,
            taunted: false,
            rush_dir: 1.0,
            phase2: false,
            poise: kind.max_poise(),
            max_poise: kind.max_poise(),
            pressure: 0.0,
            since_hit: 9.0,
            pow: 1.0,
            guard_t: 0.0,
            dormant: None,
            quiet: false,
        }
    }

    /// Scale a fresh supe to how far you've come (absorbed supes so far).
    pub fn scale(&mut self, absorbed: usize) {
        self.pow = 1.0 + 0.22 * absorbed as f32;
        self.max_hp *= 1.0 + 0.3 * absorbed as f32;
        self.hp = self.max_hp;
        self.max_poise *= 1.0 + 0.2 * absorbed as f32;
        self.poise = self.max_poise;
    }

    /// Blows in quick succession past this count draw a counter.
    fn mash_limit(&self) -> f32 {
        match self.kind {
            RKind::Blitz | RKind::Lumen => 3.0,
            RKind::Paragon | RKind::Prime => 4.0,
            RKind::Bulwark | RKind::Warden | RKind::Hale | RKind::Regal | RKind::Handler => 5.0,
            RKind::Gravitas | RKind::Static | RKind::Riptide | RKind::Pontifex => 4.0,
        }
    }

    /// Committed: winding up, swinging or countering. Blows land but don't interrupt.
    pub fn armoured(&self) -> bool {
        matches!(self.state, RState::Windup { .. } | RState::Act { .. })
    }

    pub fn chest(&self) -> Vec2 {
        self.m.pos - vec2(0.0, self.m.h as f32 * 0.62)
    }
    pub fn head(&self) -> Vec2 {
        self.m.pos - vec2(0.0, self.m.h as f32 * 0.9)
    }
    pub fn fighting(&self) -> bool {
        !matches!(self.state, RState::Broken | RState::Absorbed | RState::Dead) && !self.gone
    }
    pub fn flying(&self) -> bool {
        self.kind.flies() && !matches!(self.state, RState::Knocked { .. } | RState::Broken)
    }

    /// Damage multiplier for incoming blows.
    pub fn soak(&self) -> f32 {
        match self.kind {
            RKind::Bulwark if self.stagger <= 0.0 => 0.22,
            RKind::Blitz if matches!(self.state, RState::Act { mv: Move::Rush, .. }) => 0.0,
            RKind::Prime if self.stagger <= 0.0 => 0.6,
            RKind::Hale if self.stagger <= 0.0 => 0.7,
            RKind::Handler if self.stagger <= 0.0 => 0.6,
            // Invulnerable by inheritance: only a stagger (a wall, a car, a broken guard) opens him.
            RKind::Regal if self.stagger <= 0.0 => 0.12,
            _ if self.stagger > 0.0 => 1.5,
            _ => 1.0,
        }
    }

    /// Returns true if it broke (fell to its knees) now.
    pub fn hurt(&mut self, dmg: f32, imp: Vec2) -> bool {
        if matches!(self.state, RState::Absorbed | RState::Dead) {
            return false;
        }
        if self.state == RState::Broken {
            self.hp -= dmg;
            if self.hp < -self.max_hp * 0.4 {
                self.state = RState::Dead;
            }
            return false;
        }
        let soak = self.soak();
        self.hp -= dmg * soak;
        self.hit_flash = 0.1;
        if dmg > 0.5 {
            self.pressure += 1.0;
            self.since_hit = 0.0;
        }
        let staggered = self.stagger > 0.0;
        if !staggered && self.guard_t > 0.0 {
            // Guard up: the blow lands but can't break it again yet.
            self.m.vel += imp * 0.05;
        } else if !staggered && dmg > 0.0 {
            // Poise takes the blow; heavy hits (big impulse) take more of it.
            self.poise -= dmg * (0.6 + imp.length() / 1500.0);
            if self.poise <= 0.0 {
                // Broken guard: stagger, open to punishment.
                self.poise = self.max_poise;
                self.stagger = if matches!(self.kind, RKind::Bulwark | RKind::Regal) { 2.2 } else { 1.4 };
                self.pressure = 0.0;
                self.state = RState::Knocked { t: 0.35 + imp.length() / 5000.0 };
                self.m.vel = imp * 0.6;
            } else if self.armoured() || soak < 0.5 {
                // It rang off: committed supes don't flinch.
                self.m.vel += imp * 0.05;
            } else {
                self.m.vel += imp * 0.12;
            }
        } else if imp.length() > 900.0 {
            self.state = RState::Knocked { t: 0.5 + imp.length() / 4000.0 };
            self.m.vel = imp * 0.75;
        } else {
            self.m.vel += imp * 0.3;
        }
        if self.hp <= 0.0 {
            self.hp = 0.0;
            self.state = RState::Broken;
            self.m.vel = vec2(imp.x * 0.2, 0.0);
            return true;
        }
        if matches!(self.kind, RKind::Prime | RKind::Hale | RKind::Regal | RKind::Handler) && !self.phase2 && self.hp < self.max_hp * 0.5 {
            self.phase2 = true;
        }
        false
    }

    fn pick_move(&self, rng: &mut Rng, dist: f32) -> Move {
        let special = self.special_t <= 0.0;
        match self.kind {
            RKind::Paragon => {
                if special {
                    if rng.chance(0.5) { Move::Grab } else { Move::Charge }
                } else if dist < 46.0 {
                    Move::Combo
                } else {
                    Move::Charge
                }
            }
            RKind::Bulwark => {
                if special {
                    if dist < 60.0 { Move::Grab } else { Move::Pound }
                } else if dist < 50.0 {
                    if rng.chance(0.6) { Move::Haymaker } else { Move::Combo }
                } else {
                    Move::Pound
                }
            }
            RKind::Blitz => {
                if special {
                    Move::Rush
                } else {
                    Move::Combo
                }
            }
            RKind::Lumen => {
                if special {
                    Move::Laser
                } else if dist < 50.0 {
                    Move::Combo
                } else {
                    Move::Bolt
                }
            }
            RKind::Warden => {
                if special {
                    if dist < 60.0 { Move::Grab } else { Move::Pound }
                } else if dist < 50.0 {
                    if rng.chance(0.5) { Move::Haymaker } else { Move::Combo }
                } else if rng.chance(0.6) {
                    Move::Bolt
                } else {
                    Move::Charge
                }
            }
            RKind::Hale => {
                if special {
                    if self.phase2 {
                        *rng.pick(&[Move::Laser, Move::Grab, Move::Pound])
                    } else if dist < 60.0 {
                        Move::Grab
                    } else {
                        Move::Pound
                    }
                } else if dist < 50.0 {
                    if rng.chance(0.5) { Move::Haymaker } else { Move::Combo }
                } else if rng.chance(0.5) {
                    Move::Bolt
                } else {
                    Move::Charge
                }
            }
            RKind::Handler => {
                // Everything it took from you, and everything you took from them.
                if special {
                    *rng.pick(&if self.phase2 { [Move::Laser, Move::Pin, Move::Smite, Move::Rain, Move::Grab] } else { [Move::Pound, Move::Pin, Move::Laser, Move::Grab, Move::Grab] })
                } else if dist < 50.0 {
                    if rng.chance(0.5) { Move::Haymaker } else { Move::Combo }
                } else if rng.chance(0.5) {
                    Move::Bolt
                } else {
                    Move::Charge
                }
            }
            RKind::Gravitas => {
                if special {
                    Move::Pin
                } else if dist < 46.0 {
                    Move::Combo
                } else if rng.chance(0.6) {
                    Move::Bolt
                } else {
                    Move::Charge
                }
            }
            RKind::Static => {
                if special {
                    Move::Smite
                } else if dist < 46.0 {
                    Move::Combo
                } else {
                    Move::Bolt
                }
            }
            RKind::Riptide => {
                if special {
                    if dist < 60.0 { Move::Grab } else { Move::Surge }
                } else if dist < 50.0 {
                    if rng.chance(0.5) { Move::Haymaker } else { Move::Combo }
                } else {
                    Move::Charge
                }
            }
            RKind::Regal => {
                if special {
                    if rng.chance(0.5) { Move::Decree } else { Move::Pound }
                } else if dist < 50.0 {
                    if rng.chance(0.6) { Move::Haymaker } else { Move::Combo }
                } else {
                    Move::Charge
                }
            }
            RKind::Pontifex => {
                if special {
                    Move::Rain
                } else if dist < 46.0 {
                    Move::Combo
                } else if rng.chance(0.7) {
                    Move::Bolt
                } else {
                    Move::Charge
                }
            }
            RKind::Prime => {
                if special {
                    *rng.pick(&[Move::Grab, Move::Laser, Move::Rush, Move::Pound, Move::Pin, Move::Smite])
                } else if dist < 50.0 {
                    if rng.chance(0.5) { Move::Haymaker } else { Move::Combo }
                } else if rng.chance(0.5) {
                    Move::Charge
                } else {
                    Move::Bolt
                }
            }
        }
    }

    pub fn step(&mut self, w: &mut World, target: Vec2, target_vel: Vec2, player_down: bool, dt: f32, rng: &mut Rng, out: &mut Vec<ROut>, cues: &mut Vec<Cue>) {
        self.phase += dt;
        self.hit_flash = (self.hit_flash - dt).max(0.0);
        let was_staggered = self.stagger > 0.0;
        self.stagger = (self.stagger - dt).max(0.0);
        self.guard_t = (self.guard_t - dt).max(0.0);
        self.special_t -= dt;
        self.since_hit += dt;
        self.pressure = (self.pressure - dt * 1.4).max(0.0);
        if self.since_hit > 1.5 {
            self.poise = (self.poise + self.max_poise * 0.5 * dt).min(self.max_poise);
        }
        let me = self.chest();
        // Out of a stagger: guard up, and it bursts out at you.
        if was_staggered && self.stagger <= 0.0 && self.fighting() && self.state != RState::Broken {
            self.guard_t = 3.0;
            self.pressure = self.mash_limit();
            if let RState::Knocked { .. } = self.state {
                self.state = RState::Recover { t: 0.05 };
            }
        }
        // Mashing draws a counter (unless it's already staggered or mid-move).
        if self.pressure >= self.mash_limit() && self.stagger <= 0.0 && matches!(self.state, RState::Idle { .. } | RState::Recover { .. }) {
            self.pressure = 0.0;
            self.state = RState::Windup { t: if self.kind == RKind::Bulwark { 0.3 } else { 0.22 }, mv: Move::Counter };
            out.push(ROut::Say(match self.kind {
                RKind::Paragon => "\"Enough!\"",
                RKind::Bulwark => "\"My turn.\"",
                RKind::Blitz => "\"Too slow.\"",
                RKind::Lumen => "\"Don't touch me.\"",
                RKind::Prime => "\"Child.\"",
                RKind::Warden => "\"Repel.\"",
                RKind::Hale => "\"No. You don't get to do that.\"",
                RKind::Handler => "\"I made you better than this.\"",
                RKind::Gravitas => "\"Sit. Down.\"",
                RKind::Static => "\"Can I get an amen?\"",
                RKind::Riptide => "\"Back of the flags, mate.\"",
                RKind::Regal => "\"How dare you.\"",
                RKind::Pontifex => "\"Kneel.\"",
            }));
        }
        let d = target - me;
        let dist = d.length();
        if !matches!(self.state, RState::Knocked { .. } | RState::Broken) && d.x.abs() > 4.0 {
            self.facing = d.x.signum();
        }
        let flies = self.flying();
        let speed = match self.kind {
            RKind::Bulwark => 140.0,
            RKind::Warden | RKind::Hale => 190.0,
            RKind::Blitz => 320.0,
            RKind::Lumen => 240.0,
            RKind::Regal => 170.0,
            RKind::Static | RKind::Pontifex => 230.0,
            RKind::Handler => 260.0,
            _ => 280.0,
        } * if self.phase2 { 1.25 } else { 1.0 };
        let mut ram = None;
        let mut gravity = !flies;
        match self.state {
            RState::Arrive { t } => {
                let t = t + dt;
                gravity = !self.kind.flies();
                if self.kind.flies() {
                    self.m.vel = vec2(0.0, 320.0) * (1.0 - t / 1.2).max(0.1);
                } else {
                    ram = Some(Ram { power: 200.0, radius: 14.0 });
                }
                if t > 1.0 || self.m.on_ground {
                    if !self.kind.flies() && self.m.on_ground {
                        out.push(ROut::Shock { at: self.m.pos, r: 140.0 });
                    }
                    self.state = RState::Idle { t: 0.6 };
                    out.push(ROut::Say(match self.kind {
                        RKind::Paragon => "\"Citizens, stay back. I've got this.\"",
                        RKind::Bulwark => "\"Go on then. Hit me.\"",
                        RKind::Blitz => "\"Blink and you'll miss it, mate.\"",
                        RKind::Lumen => "\"Smile, darling. We're live.\"",
                        RKind::Prime => "\"So you're what they've been whispering about.\"",
                        RKind::Warden => "\"Specimen sighted. Engaging.\"",
                        RKind::Hale => "\"Your friend's hand is on my desk. I took it back the night you came. Come and take it.\"",
                        RKind::Handler => "\"You were the first I made. You're still my favourite. Come here.\"",
                        RKind::Gravitas => "\"Everything falls, eventually. Let me show you.\"",
                        RKind::Static => "\"Brothers and sisters, the Lord sent me a demon. Watch me send it back.\"",
                        RKind::Riptide => "\"Nobody drowns on my beach. Nobody but you.\"",
                        RKind::Regal => "\"One does not run. One is run FROM.\"",
                        RKind::Pontifex => "\"Repent. Or don't. You burn the same.\"",
                    }));
                } else {
                    self.state = RState::Arrive { t };
                }
            }
            RState::Idle { t } => {
                let t = t - dt;
                // Close in (or keep range, for Lumen).
                let want_dist = match self.kind {
                    RKind::Lumen | RKind::Static | RKind::Pontifex => 200.0,
                    RKind::Gravitas => 150.0,
                    _ => 30.0,
                };
                let dir = if dist > want_dist + 20.0 {
                    d.normalize_or_zero()
                } else if dist < want_dist - 40.0 {
                    -d.normalize_or_zero()
                } else {
                    Vec2::ZERO
                };
                let bob = if flies { vec2(0.0, (self.phase * 3.0).sin() * 20.0) } else { Vec2::ZERO };
                let want = if flies { dir * speed + bob } else { vec2(dir.x * speed, self.m.vel.y) };
                let k = (dt * 6.0).min(1.0);
                self.m.vel.x += (want.x - self.m.vel.x) * k;
                if flies {
                    self.m.vel.y += (want.y - self.m.vel.y) * k;
                    // Supes plough through what's between you.
                    ram = Some(Ram { power: 180.0, radius: 12.0 });
                }
                if !flies && self.m.on_ground && self.m.vel.x.abs() > 10.0 {
                    // Hop walls rather than stand at them.
                    let ahead = (self.m.pos.x + self.facing * 12.0) as i32;
                    if w.walk_blocked(ahead, self.m.pos.y as i32 - 20) {
                        self.m.vel.y = -520.0;
                    }
                }
                if t <= 0.0 && !player_down {
                    let mv = self.pick_move(rng, dist);
                    let wind = match mv {
                        Move::Combo => 0.25,
                        Move::Haymaker => 0.55,
                        Move::Charge => 0.45,
                        Move::Grab => 0.4,
                        Move::Pound => 0.5,
                        Move::Rush => 0.6,
                        Move::Bolt => 0.35,
                        Move::Laser => 0.7,
                        Move::Counter => 0.22,
                        Move::Pin => 0.65,
                        Move::Smite => 0.8,
                        Move::Surge => 0.6,
                        Move::Decree => 0.5,
                        Move::Rain => 0.7,
                    };
                    let in_range = match mv {
                        Move::Combo | Move::Haymaker => dist < 52.0,
                        Move::Grab => dist < 160.0,
                        _ => true,
                    };
                    if in_range {
                        if matches!(mv, Move::Grab | Move::Rush | Move::Laser | Move::Pound | Move::Pin | Move::Smite | Move::Surge | Move::Decree | Move::Rain) {
                            self.special_t = rng.range(6.0, 9.0) * if self.phase2 { 0.7 } else { 1.0 };
                        }
                        self.state = RState::Windup { t: wind, mv };
                    } else {
                        self.state = RState::Idle { t: 0.2 };
                    }
                } else {
                    self.state = RState::Idle { t };
                }
            }
            RState::Windup { t, mv } => {
                self.m.vel *= 0.85;
                if !flies {
                    self.m.vel.y += 0.0;
                }
                let t = t - dt;
                if t <= 0.0 {
                    self.state = RState::Act { t: 0.0, mv, n: 0 };
                    match mv {
                        Move::Charge => {
                            self.m.vel = d.normalize_or(vec2(self.facing, 0.0)) * 820.0;
                            cues.push(Cue::Whoosh(me));
                        }
                        Move::Grab => {
                            self.m.vel = d.normalize_or(vec2(self.facing, 0.0)) * 700.0;
                        }
                        Move::Pound => {
                            self.m.vel = vec2(d.x.clamp(-300.0, 300.0), -650.0);
                        }
                        Move::Rush => {
                            self.rush_dir = if rng.chance(0.5) { 1.0 } else { -1.0 };
                        }
                        Move::Laser => {
                            let a = d.y.atan2(d.x);
                            let sweep = if rng.chance(0.5) { 0.9 } else { -0.9 };
                            out.push(ROut::Laser { from: self.head(), a0: a - sweep, a1: a + sweep, dur: 1.1 });
                            out.push(ROut::Qte(Qte { kind: QteKind::Press { key: QKey::Dash }, what: QteWhat::Laser, t: 0.9, total: 0.9, rival: self.idx, result: None, shown: 0.0 }));
                        }
                        Move::Pin => {
                            out.push(ROut::Qte(Qte { kind: QteKind::Mash { need: 12, got: 0 }, what: QteWhat::Pin, t: 2.3, total: 2.3, rival: self.idx, result: None, shown: 0.0 }));
                        }
                        Move::Smite => {
                            out.push(ROut::Qte(Qte { kind: QteKind::Press { key: QKey::Jump }, what: QteWhat::Smite, t: 0.8, total: 0.8, rival: self.idx, result: None, shown: 0.0 }));
                        }
                        Move::Surge => {
                            let dir = d.x.signum();
                            out.push(ROut::Flood { at: self.m.pos + vec2(dir * 20.0, -4.0), dir });
                            out.push(ROut::Qte(Qte { kind: QteKind::Press { key: QKey::Jump }, what: QteWhat::Surge, t: 0.85, total: 0.85, rival: self.idx, result: None, shown: 0.0 }));
                        }
                        Move::Decree => {
                            out.push(ROut::Summon { at: self.m.pos, n: if self.phase2 { 3 } else { 2 } });
                        }
                        Move::Rain => {
                            for k in -2..=2 {
                                out.push(ROut::Fire { at: vec2(target.x + k as f32 * 22.0, target.y) });
                            }
                            out.push(ROut::Qte(Qte { kind: QteKind::Press { key: QKey::Dash }, what: QteWhat::Rain, t: 0.85, total: 0.85, rival: self.idx, result: None, shown: 0.0 }));
                        }
                        _ => {}
                    }
                } else {
                    self.state = RState::Windup { t, mv };
                }
            }
            RState::Act { t, mv, n } => {
                let t = t + dt;
                let mut n = n;
                let mut done = false;
                match mv {
                    Move::Combo => {
                        let hits = 3;
                        let step = if self.kind == RKind::Blitz { 0.12 } else { 0.24 };
                        if t > step * (n as f32 + 1.0) {
                            if dist < 46.0 {
                                let last = n + 1 == hits;
                                let knock = if last { vec2(self.facing * 700.0, -260.0) } else { vec2(self.facing * 120.0, 0.0) };
                                out.push(ROut::Hit { dmg: if last { 20.0 } else { 11.0 } * self.pow, knock, at: me + d.normalize_or_zero() * 14.0 });
                            }
                            n += 1;
                            self.m.vel.x += self.facing * 120.0;
                            cues.push(Cue::Whoosh(me));
                            if n >= hits {
                                done = true;
                            }
                        }
                    }
                    Move::Haymaker => {
                        if n == 0 && t > 0.08 {
                            n = 1;
                            cues.push(Cue::Whoosh(me));
                            if dist < 56.0 {
                                out.push(ROut::Hit { dmg: 34.0 * self.pow, knock: vec2(self.facing * 950.0, -320.0), at: me + d.normalize_or_zero() * 16.0 });
                            }
                        }
                        done = t > 0.4;
                    }
                    Move::Charge => {
                        ram = Some(Ram { power: 220.0, radius: 14.0 });
                        if n == 0 && dist < 28.0 {
                            n = 1;
                            out.push(ROut::Hit { dmg: 30.0 * self.pow, knock: self.m.vel.normalize_or_zero() * 1000.0 + vec2(0.0, -200.0), at: me });
                            self.m.vel *= 0.3;
                        }
                        done = t > 0.45;
                        if done {
                            self.m.vel *= 0.2;
                        }
                    }
                    Move::Grab => {
                        if self.kind.flies() {
                            ram = Some(Ram { power: 180.0, radius: 12.0 });
                        }
                        if n == 0 && dist < 30.0 {
                            n = 1;
                            self.m.vel = Vec2::ZERO;
                            let (what, need, time) = match self.kind {
                                RKind::Bulwark => (QteWhat::Hug, 14, 2.4),
                                _ => (QteWhat::Grapple, 11, 2.2),
                            };
                            out.push(ROut::Qte(Qte { kind: QteKind::Mash { need, got: 0 }, what, t: time, total: time, rival: self.idx, result: None, shown: 0.0 }));
                            done = true;
                        }
                        if t > 0.5 {
                            done = true;
                        }
                    }
                    Move::Pound => {
                        gravity = true;
                        if n == 0 && t > 0.1 && self.m.on_ground {
                            n = 1;
                            out.push(ROut::Shock { at: self.m.pos, r: 170.0 });
                            self.stagger = if self.kind == RKind::Bulwark { 1.8 } else { 0.6 };
                            done = true;
                        }
                        if t > 2.0 {
                            done = true;
                        }
                    }
                    Move::Rush => {
                        // Three passes; each is a press.
                        if n < 3 && t > 0.15 + n as f32 * 0.9 {
                            n += 1;
                            let from = self.rush_dir;
                            self.rush_dir = -self.rush_dir;
                            self.m.pos = vec2(target.x + from * 90.0, self.m.pos.y);
                            let key = if from > 0.0 { QKey::Right } else { QKey::Left };
                            out.push(ROut::Qte(Qte { kind: QteKind::Press { key }, what: QteWhat::Rush, t: 0.75, total: 0.75, rival: self.idx, result: None, shown: 0.0 }));
                        }
                        done = n >= 3 && t > 0.15 + 3.0 * 0.9;
                        if done {
                            self.stagger = 1.2;
                        }
                    }
                    Move::Bolt => {
                        if n == 0 {
                            n = 1;
                            let lead = target + target_vel * (dist / 600.0) * 0.6;
                            out.push(ROut::Bolt { from: me + vec2(self.facing * 8.0, -4.0), dir: (lead - me).normalize_or(vec2(self.facing, 0.0)) });
                            if self.phase2 || self.kind == RKind::Lumen && rng.chance(0.4) {
                                n = 0;
                            }
                        }
                        done = t > 0.35;
                    }
                    Move::Laser => {
                        self.m.vel *= 0.8;
                        done = t > 1.2;
                    }
                    Move::Pin | Move::Smite | Move::Surge | Move::Rain => {
                        self.m.vel *= 0.8;
                        done = t > 0.9;
                    }
                    Move::Decree => {
                        done = t > 0.4;
                    }
                    Move::Counter => {
                        if n == 0 {
                            n = 1;
                            match self.kind {
                                RKind::Blitz => {
                                    // Behind you, then the hit.
                                    self.m.pos.x = target.x + (target.x - self.m.pos.x).signum() * 22.0;
                                    self.facing = (target.x - self.m.pos.x).signum();
                                    out.push(ROut::Hit { dmg: 22.0 * self.pow, knock: vec2(self.facing * 900.0, -300.0), at: target });
                                }
                                RKind::Lumen => {
                                    // A flash that throws you back, and she's away.
                                    out.push(ROut::Shock { at: me, r: 110.0 });
                                    if dist < 110.0 {
                                        out.push(ROut::Hit { dmg: 16.0 * self.pow, knock: vec2(self.facing * 800.0, -400.0), at: target });
                                    }
                                    self.m.vel = vec2(-self.facing * 600.0, -200.0);
                                }
                                _ => {
                                    out.push(ROut::Shock { at: self.m.pos, r: 80.0 });
                                    if dist < 80.0 {
                                        out.push(ROut::Hit { dmg: 24.0 * self.pow, knock: vec2(self.facing * 1100.0, -380.0), at: target });
                                    }
                                }
                            }
                            cues.push(Cue::Whoosh(me));
                        }
                        done = t > 0.2;
                    }
                }
                self.state = if done { RState::Recover { t: if self.kind == RKind::Blitz { 0.9 } else { 0.5 } } } else { RState::Act { t, mv, n } };
            }
            RState::Recover { t } => {
                self.m.vel.x *= 0.85;
                if flies {
                    self.m.vel.y *= 0.85;
                }
                let t = t - dt;
                self.state = if t <= 0.0 { RState::Idle { t: rng.range(0.2, 0.6) * if self.phase2 { 0.6 } else { 1.0 } } } else { RState::Recover { t } };
            }
            RState::Knocked { t } => {
                gravity = true;
                if self.m.vel.length() > 300.0 {
                    ram = Some(Ram { power: 120.0 + self.m.vel.length() * 0.25, radius: 14.0 });
                }
                let t = t - dt;
                if t <= 0.0 && (self.m.on_ground || flies) {
                    self.state = RState::Recover { t: 0.4 };
                } else {
                    self.state = RState::Knocked { t: t.max(-2.0) };
                }
            }
            RState::Broken => {
                gravity = true;
                self.m.vel.x *= 0.9;
            }
            RState::Absorbed | RState::Dead => {
                return;
            }
        }
        if gravity {
            self.m.vel.y = (self.m.vel.y + 1400.0 * w.grav_at(self.m.pos.y - 10.0) * dt).min(1100.0);
        }
        let out_m = self.m.step(w, dt, ram);
        if out_m.rammed > 0 {
            if let Some(at) = out_m.ram_at {
                cues.push(Cue::Smash(at, (out_m.rammed as f32 / 80.0).min(1.0)));
            }
        }
        if let RState::Knocked { .. } = self.state {
            if let Some((dir, sp)) = out_m.wall {
                if sp > 300.0 {
                    let at = self.chest() + vec2(dir * 6.0, 0.0);
                    w.crack(at, vec2(-dir, 0.0), sp * 0.4);
                    cues.push(Cue::Slam(at));
                    self.hp -= sp * 0.05 * self.soak().max(0.5);
                    if matches!(self.kind, RKind::Bulwark | RKind::Regal) {
                        self.stagger = 2.0;
                    }
                    if self.hp <= 0.0 {
                        self.hp = 0.0;
                        self.state = RState::Broken;
                    }
                }
            }
            if let Some(v) = out_m.landed {
                if v > 500.0 {
                    out.push(ROut::Shock { at: self.m.pos, r: 60.0 });
                }
            }
        }
        // Don't wander off the world or sink under it.
        self.m.pos.x = self.m.pos.x.clamp(20.0, w.w as f32 - 20.0);
        if self.m.pos.y < 30.0 {
            self.m.pos.y = 30.0;
            self.m.vel.y = self.m.vel.y.max(0.0);
        }
    }
}
