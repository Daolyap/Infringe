//! Rival supers (the 3D game's M9, ported): Paragon (comes for you when
//! you're corrupt) and Carrion. A rival is a body like yours (the same
//! physics: it walks, flies, rams through walls, punches holes) driven by a
//! telegraphed fight: it stalks, shows what's coming (a glow, a pause), then
//! commits: a combo, a haymaker that sends you through buildings, a dash, a
//! leap with a slam, a car thrown at you, or a grab that carries you through
//! walls while you mash E to break free. A miss leaves it OPEN (your blows
//! count double, E starts a takedown: see clash.rs). Its armour soaks blows
//! into a pool; empty, it's BROKEN; kill it and hold E on the body to absorb
//! it (souls and a perk). Beaten kinds come back a tier higher.

use super::game::{Cue, Game};
use super::player::{Event, Input, Player, Tuning, H};
use super::world::DT;
use rapier2d::prelude::RigidBodyHandle;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RKind {
    Paragon,
    Carrion,
    /// Skin nothing breaks; a grappler (STORY.md roster, 3).
    Bulwark,
    /// A speedster: dodge him and time slows for your counter (roster, 4).
    Blitz,
}

impl RKind {
    pub fn name(self) -> &'static str {
        match self {
            RKind::Paragon => "PARAGON",
            RKind::Carrion => "CARRION",
            RKind::Bulwark => "BULWARK",
            RKind::Blitz => "BLITZ",
        }
    }
    pub fn id(self) -> &'static str {
        match self {
            RKind::Paragon => "paragon",
            RKind::Carrion => "carrion",
            RKind::Bulwark => "bulwark",
            RKind::Blitz => "blitz",
        }
    }
    pub const ALL: [RKind; 4] = [RKind::Paragon, RKind::Carrion, RKind::Bulwark, RKind::Blitz];
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Attack {
    Combo,
    Haymaker,
    Dash,
    Leap,
    Throw,
    Grab,
    /// Blitz: passes through you again and again, too fast to follow.
    Blur,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Stalk,
    Tell(Attack),
    Strike(Attack),
    /// After a miss: exposed.
    Open,
    /// Rocked by a big blow.
    Stagger,
    /// Has you, and is driving you through the street.
    Carry,
    /// Armour gone: on its knees.
    Broken,
    /// In a takedown (clash.rs places it).
    Held,
    Dead,
}

pub struct Rival {
    pub kind: RKind,
    pub tier: u32,
    pub body: Player,
    pub pool: f32,
    pub max_pool: f32,
    pub mode: Mode,
    /// Seconds in this mode.
    pub t: f32,
    /// Until the next attack.
    pub cd: f32,
    /// Combo blows thrown / landed this attack.
    pub swings: u32,
    pub landed: u32,
    /// You dodged through this attack: it can't land any more.
    pub slipped: bool,
    /// Where the leap comes down (drawn as a ring).
    pub ring: Option<(f32, f32)>,
    /// A car in its hands or in flight at you.
    pub car: Option<RigidBodyHandle>,
    pub car_t: f32,
    pub carry_walls: u32,
    pub mash: u32,
    /// The dead body's spot (absorb) and how long E has been held on it.
    pub corpse: Option<(f32, f32)>,
    pub absorb_t: f32,
    /// Your side of it last tick (Blitz's passes).
    pub last_dx: f32,
    last_punch: bool,
    rng: super::rng::Rng,
}

pub const OPEN_K: f32 = 2.0;
pub const MASH_TO_ESCAPE: u32 = 9;
pub const CARRY_S: f32 = 2.2;
pub const ABSORB_S: f32 = 1.4;
/// Bulwark's skin: what gets through while it isn't open.
pub const BULWARK_SOAK: f32 = 0.3;
/// Seconds at the top alert before a second rival joins the first.
pub const TEAM_S: f32 = 15.0;
/// Blitz's flurry: how fast he runs, how long it lasts.
pub const BLUR_SPEED: f32 = 1150.0;
pub const BLUR_S: f32 = 1.5;
/// Read him (dodge through a pass): sim seconds of slow time for your counter.
pub const READ_S: f32 = 0.45;
/// What gets through to Blitz while he isn't open (he isn't there).
pub const BLITZ_SOAK: f32 = 0.15;

impl Rival {
    pub fn new(kind: RKind, tier: u32, x: f32, y: f32, seed: u64) -> Rival {
        let mut body = Player::new(x, y);
        let heavy = kind == RKind::Bulwark;
        let fast = kind == RKind::Blitz;
        body.t = Tuning {
            walk: if heavy { 118.0 } else if fast { 330.0 } else { 150.0 } * (1.0 + 0.1 * tier as f32),
            jump: if heavy { 330.0 } else { 380.0 },
            fly_top: if heavy { 470.0 } else { 560.0 },
            boost_top: if heavy { 860.0 } else { 1000.0 },
            punch_j: if heavy { 640.0 } else { 520.0 },
            haymaker_j: if heavy { 2900.0 } else { 2400.0 },
            haymaker_s: 0.5,
            ..Tuning::default()
        };
        let max_pool = if heavy { 150.0 } else if fast { 95.0 } else { 120.0 } * (1.0 + 0.5 * tier as f32);
        Rival {
            kind,
            tier,
            body,
            pool: max_pool,
            max_pool,
            mode: Mode::Stalk,
            t: 0.0,
            cd: 2.0,
            swings: 0,
            landed: 0,
            slipped: false,
            ring: None,
            car: None,
            car_t: 0.0,
            carry_walls: 0,
            mash: 0,
            corpse: None,
            absorb_t: 0.0,
            last_dx: 0.0,
            last_punch: false,
            rng: super::rng::Rng::new(seed ^ 0x51A1),
        }
    }

    pub fn title(&self) -> String {
        let roman = ["", " II", " III", " IV", " V"];
        format!("{}{}", self.kind.name(), roman[(self.tier as usize).min(4)])
    }

    pub fn chest(&self) -> (f32, f32) {
        self.body.chest()
    }

    pub fn is_open(&self) -> bool {
        matches!(self.mode, Mode::Open | Mode::Stagger)
    }

    /// What of a blow reaches the pool.
    pub fn soak(&self) -> f32 {
        if self.is_open() {
            OPEN_K
        } else if self.kind == RKind::Bulwark {
            BULWARK_SOAK
        } else if self.kind == RKind::Blitz {
            BLITZ_SOAK
        } else {
            1.0
        }
    }

    /// E presses to break its grip.
    pub fn mash_needed(&self) -> u32 {
        if self.kind == RKind::Bulwark {
            MASH_TO_ESCAPE + 6
        } else {
            MASH_TO_ESCAPE
        }
    }

    /// A blow this big rocks it back.
    pub fn poise_j(&self) -> f32 {
        if self.kind == RKind::Bulwark {
            2600.0
        } else {
            1200.0
        }
    }

    pub fn alive(&self) -> bool {
        !matches!(self.mode, Mode::Dead | Mode::Broken)
    }

    /// The glow of a tell (0..1): how close it is to committing.
    pub fn tell(&self) -> f32 {
        match self.mode {
            Mode::Tell(a) => (self.t / tell_s(a)).min(1.0),
            _ => 0.0,
        }
    }

    fn set(&mut self, m: Mode) {
        self.mode = m;
        self.t = 0.0;
        self.swings = 0;
        self.landed = 0;
        self.slipped = false;
    }
}

pub fn tell_s(a: Attack) -> f32 {
    match a {
        Attack::Combo => 0.45,
        Attack::Haymaker => 0.6,
        Attack::Dash => 0.5,
        Attack::Leap => 0.55,
        Attack::Throw => 0.3,
        Attack::Grab => 0.8,
        Attack::Blur => 0.35,
    }
}

impl Game {
    /// Send one in (the director, the F1-style dev key, an assignment).
    pub fn spawn_rival(&mut self, kind: Option<RKind>) {
        if self.rival.as_ref().map(|r| r.mode != Mode::Dead).unwrap_or(false) {
            return;
        }
        let kind = kind.unwrap_or_else(|| self.pick_kind(None));
        let side = if self.player.x < self.street.land_end as f32 * 0.5 { 1.0 } else { -1.0 };
        let r = self.make_rival(kind, side);
        self.wanted.notes.push(format!("{} IS COMING", r.title()));
        let trigger = match kind {
            RKind::Paragon => "rival_paragon",
            RKind::Carrion => "rival_carrion",
            RKind::Bulwark => "rival_bulwark",
            RKind::Blitz => "rival_blitz",
        };
        self.handler.react(trigger, self.wanted.corruption, 30.0, 1.0);
        self.cues.push(Cue::RivalArrives);
        self.rival = Some(r);
    }

    fn make_rival(&self, kind: RKind, side: f32) -> Rival {
        let tier = self.rivals_beaten.iter().filter(|k| k.as_str() == kind.id()).count() as u32;
        let x = (self.player.x + side * 420.0).clamp(40.0, self.street.land_end as f32 - 40.0);
        let y = self.street.ground as f32 - 600.0;
        let mut r = Rival::new(kind, tier, x, y.max(40.0), self.world.tick ^ 0x77 ^ (kind as u64) << 8);
        r.body.flying = true;
        r
    }

    /// Who comes: the Paragon for the corrupt, Carrion otherwise, until
    /// you've beaten one; then whoever you've beaten least (Bulwark on a tie).
    pub(crate) fn pick_kind(&self, not: Option<RKind>) -> RKind {
        let moral = if self.wanted.corruption >= 20.0 { RKind::Paragon } else { RKind::Carrion };
        let beaten = |k: RKind| self.rivals_beaten.iter().filter(|b| b.as_str() == k.id()).count();
        let mut opts: Vec<RKind> = if self.rivals_beaten.is_empty() { vec![moral] } else { vec![RKind::Bulwark, RKind::Blitz, moral] };
        opts.retain(|k| Some(*k) != not);
        if opts.is_empty() {
            opts = RKind::ALL.iter().copied().filter(|k| Some(*k) != not).collect();
        }
        opts.into_iter().min_by_key(|k| beaten(*k)).unwrap_or(RKind::Bulwark)
    }

    /// At the top alert they stop coming one at a time: a second joins
    /// the first, from your other side.
    pub fn spawn_ally(&mut self) {
        let Some(first) = self.rival.as_ref() else { return };
        if self.ally.is_some() || !first.alive() {
            return;
        }
        let kind = self.pick_kind(Some(first.kind));
        let side = if first.body.x > self.player.x { -1.0 } else { 1.0 };
        let mut r = self.make_rival(kind, side);
        r.cd = 2.5;
        self.wanted.notes.push(format!("{} JOINS {}", r.title(), first.title()));
        self.handler.react("rival_team", self.wanted.corruption, 0.0, 1.0);
        self.cues.push(Cue::RivalArrives);
        self.ally = Some(r);
    }

    /// Your blows, powers and takedowns go to the rival nearest you; a
    /// dead one gives way to a living one.
    fn rival_focus(&mut self) {
        if self.rival.is_none() {
            self.rival = self.ally.take();
            return;
        }
        let (Some(r), Some(a)) = (self.rival.as_ref(), self.ally.as_ref()) else { return };
        if self.clash.is_some() || self.player.carried || matches!(r.mode, Mode::Carry | Mode::Held) || r.absorb_t > 0.0 {
            return;
        }
        let you = self.player.chest();
        let score = |x: &Rival, other: &Rival| {
            let (cx, cy) = x.chest();
            ((cx - you.0).powi(2) + (cy - you.1).powi(2)).sqrt() + if x.mode == Mode::Dead && other.mode != Mode::Dead { 5000.0 } else { 0.0 }
        };
        if score(a, r) + 40.0 < score(r, a) {
            std::mem::swap(&mut self.rival, &mut self.ally);
        }
    }

    /// Force the next attack (tests, the dev key).
    pub fn force_attack(&mut self, a: Attack) {
        if let Some(r) = self.rival.as_mut() {
            if !matches!(r.mode, Mode::Dead | Mode::Broken | Mode::Held | Mode::Carry) {
                r.set(Mode::Tell(a));
            }
        }
    }

    /// A blow on the rival: armour soaks it into the pool.
    pub(crate) fn rival_take(&mut self, energy: f32, dir: f32) {
        let Some(r) = self.rival.as_mut() else { return };
        match r.mode {
            Mode::Dead | Mode::Held => return,
            Mode::Broken => {
                // On its knees, a real blow finishes it.
                if energy > 900.0 {
                    self.kill_rival(dir);
                }
                return;
            }
            _ => {}
        }
        let k = r.soak();
        r.pool -= energy * 0.01 * k;
        if r.kind == RKind::Blitz && !r.is_open() && !matches!(r.mode, Mode::Carry) {
            // Not there: a blur, and he's on your other side.
            let side = if r.body.x > self.player.x { -1.0 } else { 1.0 };
            r.body.x = (self.player.x + side * 70.0).clamp(40.0, self.street.land_end as f32 - 40.0);
            r.body.vx = 0.0;
            self.cues.push(Cue::Evade);
            return;
        }
        let (x, y) = r.chest();
        self.cues.push(Cue::Hit { x, y, heavy: energy > 1000.0 });
        if r.pool <= 0.0 {
            r.pool = 0.0;
            r.set(Mode::Broken);
            r.body.flying = false;
            r.body.vx = dir * 200.0;
            self.wanted.notes.push(format!("{} IS BROKEN", r.title()));
            self.hitstop = self.hitstop.max(0.15);
            self.impact(0.8);
            return;
        }
        // Poise: a heavy blow rocks it back.
        if energy >= r.poise_j() && !matches!(r.mode, Mode::Carry) {
            r.set(Mode::Stagger);
            r.body.vx = dir * 520.0;
            r.body.vy = -160.0;
            r.car = None;
        }
    }

    /// The rival dies: its body is left in the street, burst open.
    pub(crate) fn kill_rival(&mut self, dir: f32) {
        let Some(r) = self.rival.as_mut() else { return };
        if r.mode == Mode::Dead {
            return;
        }
        r.set(Mode::Dead);
        if let Some(a) = self.assignment.as_mut() {
            a.act("rival_defeated");
        }
        let r = self.rival.as_mut().unwrap();
        let (x, y) = (r.body.x, r.body.y);
        let kind = r.kind;
        let id = self.people.spawn(x, y);
        if let Some(p) = self.people.list.iter_mut().find(|p| p.id == id) {
            p.dress_rival(kind);
            p.blamed = false;
            p.go_limp();
            let mut rng = self.people.rng.clone();
            super::people::People::sever(p, &mut self.world, 3, (dir * 500.0, -300.0), &mut rng);
            super::people::People::burst(p, &mut self.world, 2, (dir * 300.0, -200.0), &mut rng);
            self.people.rng = rng;
        }
        if let Some(r) = self.rival.as_mut() {
            r.corpse = Some((x, y - 10.0));
        }
        self.kills += 1;
        self.hitstop = self.hitstop.max(0.25);
        self.impact(1.0);
        self.cues.push(Cue::Burst { x, y: y - 20.0 });
        self.wanted.notes.push("HOLD E ON THE BODY: ABSORB".into());
        self.handler.react("rival_dead", self.wanted.corruption, 0.0, 1.0);
    }

    /// Hold E over a dead rival: take it in.
    fn absorb_step(&mut self, use_: bool) {
        let (px, py) = self.player.chest();
        let Some(r) = self.rival.as_mut() else { return };
        let Some((cx, cy)) = r.corpse else { return };
        if !use_ || (cx - px).abs() > 40.0 || (cy - py).abs() > 50.0 || self.held != super::game::Held::None {
            r.absorb_t = 0.0;
            return;
        }
        r.absorb_t += DT;
        if r.absorb_t < ABSORB_S {
            return;
        }
        let kind = r.kind;
        let tier = r.tier;
        self.rival = None;
        self.rivals_beaten.push(kind.id().into());
        self.souls += 5 + tier * 3;
        match kind {
            RKind::Paragon => self.player.damage_k = (self.player.damage_k * 0.8).max(0.4),
            RKind::Carrion => self.player.max_health += 25.0,
            RKind::Bulwark => self.player.poise = (self.player.poise * 0.6).max(0.25),
            RKind::Blitz => {
                self.player.t.iframe_s *= 1.5;
                self.player.t.dodge_cd_s *= 0.7;
            }
        }
        self.player.health = self.player.max_health;
        // The body goes up as souls.
        for p in self.people.list.iter_mut() {
            let (x, y) = p.centre();
            if (x - cx).abs() < 30.0 && (y - cy).abs() < 40.0 && !p.alive {
                for g in p.gone.iter_mut() {
                    *g = true;
                }
                p.bleeders.clear();
            }
        }
        for k in 0..80 {
            let s = self.world.rand_shade();
            let a = k as f32 * 0.4;
            self.world.spawn(cx + a.cos() * 10.0, cy + a.sin() * 10.0, (px - cx) * 2.0 + a.cos() * 60.0, (py - cy) * 2.0 - 90.0, super::material::Mat::Soul, s);
        }
        self.cues.push(Cue::Absorb { x: cx, y: cy });
        self.hitstop = self.hitstop.max(0.3);
        self.wanted.notes.push(match kind {
            RKind::Paragon => "ABSORBED: THEIR SKIN IS YOURS (HARM TAKEN -20%)".into(),
            RKind::Carrion => "ABSORBED: THEIR HUNGER IS YOURS (+25 VITAE)".into(),
            RKind::Bulwark => "ABSORBED: THEIR WEIGHT IS YOURS (KNOCKED BACK 40% LESS)".into(),
            RKind::Blitz => "ABSORBED: THEIR SPEED IS YOURS (DODGES LAST LONGER)".into(),
        });
        self.handler.react("absorb", self.wanted.corruption, 0.0, 1.0);
    }

    /// The director: one comes at the top alert now and then.
    fn rival_director(&mut self) {
        if self.wanted.stars >= 4 && self.rival.is_none() {
            self.rival_timer += DT;
            if self.rival_timer > 25.0 {
                self.rival_timer = 0.0;
                self.spawn_rival(None);
            }
        } else {
            self.rival_timer = 0.0;
        }
        let first_up = self.rival.as_ref().map(|r| r.alive()).unwrap_or(false);
        if self.wanted.stars >= super::wanted::MAX_STARS && first_up && self.ally.is_none() {
            self.ally_timer += DT;
            if self.ally_timer > TEAM_S {
                self.ally_timer = 0.0;
                self.spawn_ally();
            }
        } else if !first_up {
            self.ally_timer = 0.0;
        }
    }

    /// Your part: E to absorb (takedowns are clash.rs).
    pub(crate) fn rival_you_step(&mut self, inp: &Input) {
        self.absorb_step(inp.use_);
        // While carried: every E press counts toward breaking free.
        if self.player.carried && self.rival.as_ref().map(|r| r.mode == Mode::Carry).unwrap_or(false) {
            if inp.use_ && !self.last_use {
                if let Some(r) = self.rival.as_mut() {
                    r.mash += 1;
                }
            }
        }
    }

    /// The rival's tick (at the world's speed: time bend slows it too).
    pub(crate) fn rival_step(&mut self) {
        self.read_t = (self.read_t - DT).max(0.0);
        self.rival_director();
        self.rival_focus();
        self.rival_tick(false);
        if self.ally.is_some() {
            // The second waits its turn while the first is at you (one
            // attack at a time reads; two at once is just unfair).
            let busy = self.clash.is_some() || self.player.carried || self.rival.as_ref().map(|r| matches!(r.mode, Mode::Tell(_) | Mode::Strike(_) | Mode::Carry | Mode::Held)).unwrap_or(false);
            std::mem::swap(&mut self.rival, &mut self.ally);
            self.rival_tick(busy);
            std::mem::swap(&mut self.rival, &mut self.ally);
        }
    }

    fn rival_tick(&mut self, second: bool) {
        let Some(mut r) = self.rival.take() else { return };
        if second && r.mode == Mode::Stalk {
            r.cd = r.cd.max(0.6);
        }
        if r.mode == Mode::Dead {
            self.rival = Some(r);
            return;
        }
        r.t += DT;
        r.cd -= DT;
        let you = (self.player.x, self.player.y);
        let ychest = self.player.chest();
        let (rx, ry) = (r.body.x, r.body.y);
        let dx = you.0 - rx;
        let dist = (dx * dx + (you.1 - ry).powi(2)).sqrt();
        let face = if dx.abs() > 2.0 { dx.signum() } else { r.body.facing };
        let mut inp = Input { aim: (face, -0.05), ..Default::default() };
        let mut punch = false;
        let dodging = self.player.dodging();
        // Up in the air with you: it flies too.
        let you_high = self.player.flying || you.1 < self.street.ground as f32 - 120.0;
        match r.mode {
            Mode::Stalk => {
                r.body.flying = you_high;
                if you_high {
                    let (ux, uy) = norm((dx, ychest.1 - r.chest().1));
                    let want = if dist > 120.0 { 1.0 } else if dist < 70.0 { -1.0 } else { 0.0 };
                    inp.move_x = ux * want;
                    inp.move_y = uy * want;
                    inp.boost = dist > 400.0;
                } else {
                    // Circle at a distance, feint now and then.
                    let want = 110.0 + (r.t * 1.3).sin() * 25.0;
                    inp.move_x = if dist > want + 30.0 { face } else if dist < want - 30.0 { -face } else { 0.0 };
                    if dist > 500.0 {
                        inp.boost = true;
                    }
                }
                if r.cd <= 0.0 && dist < 420.0 && !self.player.down {
                    let mut a = self.pick_attack(&mut r, dist);
                    if second && a == Attack::Grab {
                        // Only the one in front grabs (takedowns follow it).
                        a = Attack::Haymaker;
                    }
                    r.set(Mode::Tell(a));
                    let (x, y) = r.chest();
                    self.cues.push(Cue::Tell { x, y });
                }
            }
            Mode::Tell(a) => {
                r.body.facing = face;
                if matches!(a, Attack::Haymaker) {
                    // Winding up a haymaker.
                    punch = true;
                }
                if a == Attack::Throw && r.car.is_none() {
                    // Fetch a car first (the tell runs while it walks).
                    if !self.fetch_car(&mut r, &mut inp) {
                        // No car in reach: a dash instead.
                        r.set(Mode::Tell(Attack::Dash));
                    } else if r.car.is_none() {
                        r.t = 0.0;
                    }
                }
                if let (Some(h), Attack::Throw) = (r.car, a) {
                    let (cx, cy) = r.chest();
                    self.bodies.place(h, cx, cy - 46.0, r.body.vx, r.body.vy);
                }
                if a == Attack::Leap {
                    r.ring = Some((you.0, self.floor_under(you.0, you.1)));
                }
                if r.t >= tell_s(a) && (a != Attack::Throw || r.car.is_some()) {
                    r.set(Mode::Strike(a));
                    r.body.facing = face;
                    self.strike_start(&mut r, a, face);
                }
            }
            Mode::Strike(Attack::Blur) => {
                self.blur_step(&mut r, &mut inp);
            }
            Mode::Strike(a) => {
                if dodging && !r.slipped && dist < 60.0 {
                    r.slipped = true;
                    self.cues.push(Cue::Evade);
                }
                let done = self.strike_step(&mut r, a, &mut inp, &mut punch, face, dist);
                if done {
                    if r.landed == 0 {
                        r.set(Mode::Open);
                        let (x, y) = r.chest();
                        self.cues.push(Cue::Open { x, y });
                    } else {
                        r.set(Mode::Stalk);
                        r.cd = r.rng.range(1.0, 2.2) - 0.2 * r.tier as f32;
                    }
                }
            }
            Mode::Open => {
                if r.t > 1.6 {
                    r.set(Mode::Stalk);
                    r.cd = 0.8;
                }
            }
            Mode::Stagger => {
                if r.t > 0.7 && r.body.on_ground {
                    r.set(Mode::Open);
                    r.t = 0.6;
                }
            }
            Mode::Carry => self.carry_step(&mut r, &mut inp),
            Mode::Broken => {
                r.body.flying = false;
                if r.t > 12.0 {
                    // Back on its feet with a little armour.
                    r.pool = r.max_pool * 0.3;
                    r.set(Mode::Stalk);
                    r.cd = 1.0;
                }
            }
            Mode::Held | Mode::Dead => {}
        }
        // A car in flight at you.
        if let (Some(h), false) = (r.car, matches!(r.mode, Mode::Tell(Attack::Throw))) {
            r.car_t += DT;
            match self.bodies.position(h) {
                Some((x, y)) if r.car_t < 2.0 => {
                    if (x - ychest.0).abs() < 40.0 && (y - ychest.1).abs() < 34.0 {
                        let landed = self.player.take_damage(32.0);
                        if landed > 0.0 {
                            self.knock_you((ychest.0 - x).signum() * 900.0, -260.0);
                        }
                        r.car = None;
                    }
                }
                _ => r.car = None,
            }
        }
        if !matches!(r.mode, Mode::Held | Mode::Broken) {
            // Its own body: walk, fly, punch, ram, slam (the AI's input).
            inp.punch = punch;
            r.body.step(&mut self.world, &inp);
        } else if r.mode == Mode::Broken {
            r.body.step(&mut self.world, &Input::default());
        }
        r.last_punch = punch;
        let events = std::mem::take(&mut r.body.events);
        for e in &events {
            match *e {
                Event::Punch { x, y, energy, broke } => {
                    if broke > 0 {
                        self.bodies.check(x as i32 - 60, y as i32 - 60, x as i32 + 60, y as i32 + 60);
                    }
                    let near = (x - ychest.0).abs() < 22.0 && (y - ychest.1).abs() < 28.0;
                    if near && !r.slipped {
                        let heavy = energy > 1000.0;
                        let landed = self.player.take_damage(if heavy { 26.0 } else { 9.0 });
                        if landed > 0.0 {
                            r.landed += 1;
                            if heavy {
                                // Through the wall behind you.
                                self.knock_you(r.body.facing * 1150.0, -240.0);
                            } else {
                                self.player.vx += r.body.facing * 160.0;
                            }
                        }
                    } else if near && r.slipped {
                        self.player.take_damage(0.0);
                    }
                    let old = self.people.blame;
                    self.people.blame = false;
                    self.people.hit(&mut self.world, x, y, if energy > 1000.0 { 16.0 } else { 9.0 }, energy, (r.body.facing * 600.0, -100.0));
                    self.people.blame = old;
                    self.cues.push(Cue::Hit { x, y, heavy: energy > 1000.0 });
                }
                Event::Ram { x, y, broke } => {
                    if broke > 0 {
                        self.bodies.check(x as i32 - 60, y as i32 - 60, x as i32 + 60, y as i32 + 60);
                    }
                    self.people.alarm(x, y, 300.0);
                }
                Event::Slam { x, y, speed, broke } => {
                    if broke > 0 {
                        self.bodies.check(x as i32 - 80, y as i32 - 80, x as i32 + 80, y as i32 + 80);
                    }
                    let k = (speed / 800.0).clamp(0.6, 2.0);
                    self.world.damage(x, y + 4.0, 26.0 * k, 900.0 * k, (0.0, -300.0));
                    if (you.0 - x).abs() < 70.0 * k && (you.1 - y).abs() < 60.0 && !r.slipped {
                        let landed = self.player.take_damage(24.0);
                        if landed > 0.0 {
                            r.landed += 1;
                            self.knock_you((you.0 - x).signum() * 500.0, -420.0);
                        }
                    }
                    let old = self.people.blame;
                    self.people.blame = false;
                    for side in [-1.0f32, 1.0] {
                        self.people.hit(&mut self.world, x + side * 30.0, y - 8.0, 40.0, 900.0 * k, (side * 600.0, -500.0));
                    }
                    self.people.blame = old;
                    self.people.alarm(x, y, 600.0);
                    self.cues.push(Cue::Crash { x, y, big: true });
                    self.hitstop = self.hitstop.max(0.06);
                    r.ring = None;
                }
                _ => {}
            }
        }
        // Thrown things hitting it hurt it.
        let (cx, cy) = r.chest();
        let mut blows = Vec::new();
        if let Some((vx, vy)) = self.bodies.velocity_at(&self.world, cx, cy) {
            let sp = (vx * vx + vy * vy).sqrt();
            if sp > 200.0 && r.car.is_none() {
                blows.push((sp * sp * 0.004, vx.signum()));
            }
        }
        for p in self.people.list.iter_mut() {
            if p.thrown_t > 0.0 && !p.held {
                let q = p.pts[super::people::CHEST];
                let v = ((q.x - q.px) / DT, (q.y - q.py) / DT);
                let sp = (v.0 * v.0 + v.1 * v.1).sqrt();
                if sp > 250.0 && (q.x - cx).abs() < 14.0 && (q.y - cy).abs() < 28.0 {
                    blows.push((sp * 1.6, v.0.signum()));
                    p.thrown_t = 0.0;
                    let old = (q.x, q.y);
                    // The thrown one bursts on it.
                    let mut rng = self.people.rng.clone();
                    super::people::People::burst(p, &mut self.world, 2, (-v.0 * 0.3, -200.0), &mut rng);
                    self.people.rng = rng;
                    let _ = old;
                }
            }
        }
        self.rival = Some(r);
        for (e, d) in blows {
            self.rival_take(e, d);
        }
        // Fell off the world or stuck far away: bring it back near you.
        if let Some(r) = self.rival.as_mut() {
            if r.body.y > self.world.h as f32 - 4.0 || (r.body.x - self.player.x).abs() > 1600.0 {
                r.body.x = (self.player.x + 300.0).min(self.street.land_end as f32 - 40.0);
                r.body.y = self.street.ground as f32 - 400.0;
                r.body.flying = true;
            }
        }
    }

    fn pick_attack(&mut self, r: &mut Rival, dist: f32) -> Attack {
        let car_near = self.vehicles.cars.iter().any(|c| (c.x - r.body.x).abs() < 380.0);
        let mut opts: Vec<(Attack, f32)> = vec![(Attack::Combo, if dist < 160.0 { 3.0 } else { 0.8 }), (Attack::Haymaker, 2.0), (Attack::Dash, if dist > 120.0 { 2.0 } else { 0.5 }), (Attack::Leap, 1.4), (Attack::Grab, 1.6)];
        if car_near && !self.player.flying {
            opts.push((Attack::Throw, 1.3));
        }
        if r.kind == RKind::Blitz {
            // All speed: the flurry most of all; no grabs, no cars.
            opts.retain(|o| !matches!(o.0, Attack::Grab | Attack::Throw));
            opts.push((Attack::Blur, 4.5));
            for o in opts.iter_mut() {
                if o.0 == Attack::Leap {
                    o.1 *= 0.3;
                }
            }
        }
        if r.kind == RKind::Bulwark {
            // A grappler: it wants its hands on you, and it isn't quick.
            for o in opts.iter_mut() {
                o.1 *= match o.0 {
                    Attack::Grab => 3.0,
                    Attack::Dash => 0.3,
                    Attack::Combo => 0.8,
                    _ => 1.0,
                };
            }
        }
        if self.player.flying {
            opts.retain(|o| !matches!(o.0, Attack::Leap | Attack::Throw));
        }
        let total: f32 = opts.iter().map(|o| o.1).sum();
        let mut x = r.rng.range(0.0, total);
        for (a, w) in opts {
            if x < w {
                return a;
            }
            x -= w;
        }
        Attack::Combo
    }

    fn strike_start(&mut self, r: &mut Rival, a: Attack, face: f32) {
        match a {
            Attack::Dash => {
                r.body.vx = face * 900.0;
                r.body.vy = if r.body.flying { (self.player.chest().1 - r.chest().1).clamp(-400.0, 400.0) } else { -40.0 };
            }
            Attack::Leap => {
                let (tx, _) = r.ring.unwrap_or((self.player.x, 0.0));
                r.body.flying = false;
                r.body.vy = -720.0;
                r.body.vx = (tx - r.body.x) / 1.1;
            }
            Attack::Throw => {
                if let Some(h) = r.car {
                    let (cx, cy) = r.chest();
                    let (tx, ty) = self.player.chest();
                    let (ux, uy) = norm((tx - cx, ty - (cy - 46.0) - 30.0));
                    self.bodies.throw(h, ux * 1050.0, uy * 1050.0 - 60.0, face * 3.0);
                    r.car_t = 0.0;
                    self.cues.push(Cue::Throw);
                }
            }
            Attack::Grab => {
                r.body.vx = face * 560.0;
                self.cues.push(Cue::Roar { x: r.body.x, y: r.body.y - H as f32 });
            }
            Attack::Blur => {
                r.body.flying = false;
                r.body.vx = face * BLUR_SPEED;
                r.car_t = 0.0;
            }
            _ => {}
        }
    }

    /// One tick of an attack; true when it's over.
    fn strike_step(&mut self, r: &mut Rival, a: Attack, inp: &mut Input, punch: &mut bool, face: f32, dist: f32) -> bool {
        let you = self.player.chest();
        let me = r.chest();
        let close = (you.0 - me.0).abs() < 24.0 && (you.1 - me.1).abs() < 34.0;
        match a {
            Attack::Combo => {
                inp.move_x = if close { 0.0 } else { face };
                inp.boost = r.body.flying;
                if r.body.flying {
                    let (ux, uy) = norm((you.0 - me.0, you.1 - me.1));
                    inp.move_x = ux;
                    inp.move_y = uy;
                }
                // Jab on and off: a punch fires on release.
                let beat = (r.t / 0.22) as u32;
                *punch = close && beat % 2 == 0 && r.swings < 3;
                if r.last_punch && !*punch {
                    r.swings += 1;
                }
                r.swings >= 3 || r.t > 1.6
            }
            Attack::Haymaker => {
                // Rush in with it wound up, let go at reach.
                if !close && r.t < 0.9 {
                    *punch = true;
                    r.body.vx = face * 520.0;
                    if r.body.flying {
                        let (ux, uy) = norm((you.0 - me.0, you.1 - me.1));
                        r.body.vx = ux * 520.0;
                        r.body.vy = uy * 520.0;
                    }
                    false
                } else {
                    // Let go; it's over the tick after the blow lands.
                    *punch = false;
                    if r.swings > 0 {
                        return true;
                    }
                    if r.last_punch {
                        r.swings = 1;
                    }
                    r.t > 0.95
                }
            }
            Attack::Dash => {
                if close && !r.slipped && r.landed == 0 {
                    let landed = self.player.take_damage(16.0);
                    if landed > 0.0 {
                        r.landed += 1;
                        self.knock_you(face * 700.0, -200.0);
                    }
                }
                if r.t < 0.35 {
                    r.body.vx = r.body.vx.signum() * 900.0;
                }
                r.t > 0.6
            }
            Attack::Leap => {
                // Rise, then come down on the ring.
                if r.body.vy > 0.0 && !r.body.slamming {
                    inp.down = true;
                }
                (r.body.on_ground && r.t > 0.2) || r.t > 2.5
            }
            Attack::Throw => {
                // Either it hit (car cleared) or it flew past.
                let _ = dist;
                if r.car.is_none() && r.t > 0.05 {
                    r.landed = r.landed.max(if self.player.health < self.player.max_health && self.player.hurt_t < 0.5 { 1 } else { 0 });
                }
                r.t > 1.0
            }
            // Run by blur_step instead.
            Attack::Blur => true,
            Attack::Grab => {
                // Charge on: it can barely turn.
                r.body.vx = r.body.vx.signum() * 560.0;
                if r.body.flying {
                    r.body.vy = (you.1 - me.1).clamp(-200.0, 200.0);
                }
                if close && !r.slipped && !self.player.dodging() && !self.player.down {
                    r.set(Mode::Carry);
                    // Toward the nearest building: through it, not into empty air.
                    let (cx, cy) = r.chest();
                    let solid_in = |d: f32| {
                        (8..90).map(|k| k as f32 * 4.0).find(|k| [0.0, -20.0, -40.0].iter().any(|dy| matches!(self.world.get((cx + d * k) as i32, (cy + dy) as i32).kind(), super::material::Kind::Solid))).unwrap_or(9999.0)
                    };
                    let (ahead, behind) = (solid_in(r.body.facing), solid_in(-r.body.facing));
                    if behind < ahead {
                        r.body.facing = -r.body.facing;
                    }
                    inp.aim = (r.body.facing, 0.0);
                    inp.move_x = r.body.facing;
                    r.landed = 1;
                    r.carry_walls = 0;
                    r.mash = 0;
                    self.player.carried = true;
                    self.player.flying = false;
                    self.release_power();
                    if self.held != super::game::Held::None {
                        self.throw();
                    }
                    self.wanted.notes.push("MASH E TO BREAK FREE".into());
                    self.cues.push(Cue::Grabbed);
                    return false;
                }
                r.t > 1.1
            }
        }
    }

    /// Blitz's flurry: through you, round, through you again. Dodge as he
    /// passes and you read him: time slows and he's left open.
    fn blur_step(&mut self, r: &mut Rival, inp: &mut Input) {
        let you = self.player.chest();
        let me = r.chest();
        let dx = you.0 - me.0;
        let near_y = (you.1 - me.1).abs() < 40.0;
        // Turn when well past you.
        if dx.signum() != r.body.vx.signum() && dx.abs() > 80.0 {
            r.body.vx = dx.signum() * BLUR_SPEED;
        } else {
            r.body.vx = r.body.vx.signum() * BLUR_SPEED;
        }
        r.body.facing = r.body.vx.signum();
        inp.move_x = r.body.facing;
        inp.boost = true;
        let passed = r.last_dx != 0.0 && dx.signum() != r.last_dx.signum() && near_y;
        r.last_dx = dx;
        if passed {
            if self.player.dodging() {
                // Read: the world crawls, he's exposed.
                self.read_t = READ_S;
                r.set(Mode::Open);
                r.body.vx = 0.0;
                r.last_dx = 0.0;
                self.impact(0.45);
                self.cues.push(Cue::Evade);
                self.wanted.notes.push("READ HIM: HIT HIM NOW".into());
                return;
            }
            let landed = self.player.take_damage(6.0);
            if landed > 0.0 {
                r.landed += 1;
                self.player.vx += r.body.vx.signum() * 220.0;
                self.cues.push(Cue::Hit { x: you.0, y: you.1, heavy: false });
            }
        }
        if r.t > BLUR_S {
            r.last_dx = 0.0;
            r.body.vx *= 0.2;
            if r.landed == 0 {
                r.set(Mode::Open);
            } else {
                r.set(Mode::Stalk);
                r.cd = r.rng.range(0.8, 1.6);
            }
        }
    }

    /// It has you: it runs (or flies) through whatever's in the way with
    /// you in front.
    fn carry_step(&mut self, r: &mut Rival, inp: &mut Input) {
        let dir = r.body.facing;
        r.body.flying = true;
        r.body.vx = dir * 620.0;
        r.body.vy = (self.street.ground as f32 - 30.0 - r.body.y).clamp(-120.0, 120.0) * 2.0;
        inp.boost = true;
        inp.move_x = dir;
        inp.aim = (dir, 0.0);
        let (cx, cy) = r.chest();
        // You, pinned to its chest.
        self.player.x = cx + dir * 16.0;
        self.player.y = cy + H as f32 * 0.7;
        self.player.vx = r.body.vx;
        self.player.vy = r.body.vy;
        let (px, py) = self.player.chest();
        let broke = self.world.damage(px + dir * 10.0, py, 16.0, 900.0, (dir * 500.0, -100.0));
        if broke > 0 {
            self.bodies.check(px as i32 - 60, py as i32 - 60, px as i32 + 60, py as i32 + 60);
            let old = self.people.blame;
            self.people.blame = false;
            self.people.hit(&mut self.world, px + dir * 10.0, py, 20.0, 900.0, (dir * 600.0, -100.0));
            self.people.blame = old;
        }
        if broke > 30 && r.t - r.car_t > 0.15 {
            // Each wall you go through.
            r.car_t = r.t;
            r.carry_walls += 1;
            self.player.take_damage(7.0);
            self.cues.push(Cue::Crash { x: px, y: py, big: true });
            self.hitstop = self.hitstop.max(0.04);
        }
        if r.kind == RKind::Bulwark && (((r.t + 0.2) / 0.4) as u32) != (((r.t + 0.2 - DT) / 0.4) as u32) {
            // It squeezes.
            self.player.take_damage(3.0);
            self.cues.push(Cue::Hit { x: px, y: py, heavy: false });
        }
        if r.mash >= r.mash_needed() {
            // Free: it reels.
            self.player.carried = false;
            self.player.vx = -dir * 320.0;
            self.player.vy = -200.0;
            r.set(Mode::Stagger);
            r.body.vx = dir * 200.0;
            self.wanted.notes.push("BROKE FREE".into());
            self.cues.push(Cue::Evade);
            return;
        }
        if r.t > CARRY_S || r.carry_walls >= 3 {
            self.player.carried = false;
            // At the end of it: a pound from the sky now and then (clash.rs), else hurled.
            let pound = if r.kind == RKind::Bulwark { 0.75 } else { 0.4 };
            if r.rng.chance(pound) && self.open_sky(px, py) {
                r.set(Mode::Held);
                self.begin_pound();
            } else {
                self.knock_you(dir * 1300.0, -220.0);
                self.player.take_damage(12.0);
                r.set(Mode::Stalk);
                r.cd = 1.6;
            }
        }
    }

    /// Fetch a car for the throw: walk to the nearest, tear it up.
    fn fetch_car(&mut self, r: &mut Rival, inp: &mut Input) -> bool {
        let best = self.vehicles.cars.iter().filter(|c| (c.x - r.body.x).abs() < 420.0).min_by(|a, b| (a.x - r.body.x).abs().total_cmp(&(b.x - r.body.x).abs())).map(|c| (c.id, c.x, c.len));
        let Some((id, x, len)) = best else { return false };
        let d = x - r.body.x;
        if d.abs() > len * 0.5 + 8.0 {
            inp.move_x = d.signum();
            return true;
        }
        let before = self.vehicles.wrecks.len();
        self.wreck_car(id, (0.0, -100.0), 0.0);
        if self.vehicles.wrecks.len() > before {
            let w = self.vehicles.wrecks.last_mut().unwrap();
            w.burn = 6.0;
            let h = w.h;
            self.bodies.set_held(h, true);
            r.car = Some(h);
            r.t = 0.0;
            self.cues.push(Cue::Rip { x, y: r.body.y - 20.0 });
        }
        true
    }

    /// Send you flying (through walls, if that's where it points).
    pub(crate) fn knock_you(&mut self, vx: f32, vy: f32) {
        if self.player.down {
            return;
        }
        let k = self.player.poise;
        self.player.vx = vx * k;
        self.player.vy = vy * k.sqrt();
        self.player.flying = false;
        self.player.carried = false;
        self.knock_t = 0.8 * k.sqrt();
        self.hitstop = self.hitstop.max(0.07);
    }

    /// The first solid floor at or below (x, y).
    pub(crate) fn floor_under(&self, x: f32, y: f32) -> f32 {
        let mut yy = y as i32;
        while yy < self.world.h as i32 - 1 && !matches!(self.world.get(x as i32, yy).kind(), super::material::Kind::Solid | super::material::Kind::Powder) {
            yy += 1;
        }
        yy as f32
    }

    pub(crate) fn open_sky(&self, x: f32, y: f32) -> bool {
        (1..60).all(|k| !matches!(self.world.get(x as i32, y as i32 - k * 4).kind(), super::material::Kind::Solid))
    }
}

pub(crate) fn norm(v: (f32, f32)) -> (f32, f32) {
    let l = (v.0 * v.0 + v.1 * v.1).sqrt();
    if l < 0.001 {
        (1.0, 0.0)
    } else {
        (v.0 / l, v.1 / l)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::game::Game;
    use super::super::player::{Input, Player};

    /// You on open pavement, a rival 90 cells to your right, nobody else.
    fn duel(kind: RKind) -> Game {
        let mut g = Game::new(5, 2400, 800);
        g.people.list.clear();
        g.vehicles.cars.clear();
        g.vehicles.traffic = 0;
        g.clear_lot(0, 700);
        let (x, y) = g.street.start;
        g.player = Player::new(x, y);
        g.spawn_rival(Some(kind));
        let r = g.rival.as_mut().unwrap();
        r.body = Player::new(x + 90.0, y);
        r.body.t = Rival::new(kind, 0, 0.0, 0.0, 1).body.t;
        r.cd = 99.0;
        for _ in 0..20 {
            g.step(&Input::default());
        }
        g
    }

    fn run(g: &mut Game, n: usize, inp: Input) {
        for _ in 0..n {
            g.step(&inp);
        }
    }

    #[test]
    fn it_telegraphs_then_a_haymaker_sends_you_flying() {
        let mut g = duel(RKind::Paragon);
        // It stands on your left: the blow sends you right, into the street.
        let (x, y) = (g.player.x + 100.0, g.player.y);
        g.player = Player::new(x, y);
        g.rival.as_mut().unwrap().body.x = x - 90.0;
        let hp = g.player.health;
        let x0 = g.player.x;
        g.force_attack(Attack::Haymaker);
        g.step(&Input::default());
        assert!(matches!(g.rival.as_ref().unwrap().mode, Mode::Tell(Attack::Haymaker)));
        run(&mut g, 10, Input::default());
        assert!(g.rival.as_ref().unwrap().tell() > 0.1, "it glows before it commits");
        run(&mut g, 120, Input::default());
        assert!(g.player.health < hp - 15.0, "it landed ({} -> {})", hp, g.player.health);
        assert!((g.player.x - x0).abs() > 80.0, "thrown ({} cells)", (g.player.x - x0).abs());
        assert!(!g.rival.as_ref().unwrap().is_open(), "a hit doesn't leave it open");
    }

    #[test]
    fn a_dodge_through_the_grab_leaves_it_open() {
        let mut g = duel(RKind::Carrion);
        g.force_attack(Attack::Grab);
        // Wait for the charge, then dodge through it.
        let mut opened = false;
        for k in 0..200 {
            let r = g.rival.as_ref().unwrap();
            let close = (r.body.x - g.player.x).abs() < 50.0;
            let dodge = matches!(r.mode, Mode::Strike(Attack::Grab)) && close && k % 2 == 0;
            g.step(&Input { dodge, move_x: if dodge { 1.0 } else { 0.0 }, ..Default::default() });
            opened |= g.rival.as_ref().unwrap().is_open();
            assert!(!g.player.carried, "never caught");
        }
        assert!(opened, "left open after the miss");
    }

    #[test]
    fn caught_and_carried_through_walls_mash_e_to_break_free() {
        let mut g = duel(RKind::Paragon);
        g.force_attack(Attack::Grab);
        let mut caught = false;
        for _ in 0..120 {
            g.step(&Input::default());
            if g.player.carried {
                caught = true;
                break;
            }
        }
        assert!(caught, "it grabbed you");
        // Mash.
        for k in 0..60 {
            g.step(&Input { use_: k % 2 == 0, ..Default::default() });
            if !g.player.carried {
                break;
            }
        }
        assert!(!g.player.carried, "broke free");
        assert!(g.rival.as_ref().unwrap().is_open(), "it reels");
    }

    #[test]
    fn a_piledriver_takedown_and_absorbing_the_body() {
        let mut g = duel(RKind::Carrion);
        let r = g.rival.as_mut().unwrap();
        r.mode = Mode::Open;
        r.t = 0.0;
        r.body.x = g.player.x + 24.0;
        r.body.vx = 0.0;
        assert_eq!(g.takedown_hint(), Some("TAKEDOWN"));
        let pool = g.rival.as_ref().unwrap().pool;
        g.step(&Input { use_: true, ..Default::default() });
        assert!(g.clash.is_some(), "the takedown starts");
        assert_eq!(g.clash.as_ref().unwrap().prompt, Some(super::super::clash::Key::Lmb));
        // Answer each prompt as it comes.
        let mut answered = 0;
        for _ in 0..200 {
            let want = g.clash.as_ref().and_then(|c| c.prompt);
            let inp = match want {
                Some(super::super::clash::Key::Lmb) => Input { punch: true, ..Default::default() },
                Some(super::super::clash::Key::Space) => Input { jump: true, ..Default::default() },
                Some(super::super::clash::Key::Rmb) => Input { grab: true, ..Default::default() },
                None => Input::default(),
            };
            if want.is_some() {
                answered += 1;
            }
            g.step(&inp);
            g.step(&Input::default());
            if g.clash.is_none() {
                break;
            }
        }
        assert!(g.clash.is_none() && answered >= 3, "the prompts went through ({answered})");
        let r = g.rival.as_ref().unwrap();
        assert!(r.pool < pool - 40.0, "it hurt ({pool} -> {})", r.pool);
        // Finish it: break it, kill it, absorb it.
        g.rival.as_mut().unwrap().pool = 1.0;
        g.rival_take(2000.0, 1.0);
        assert_eq!(g.rival.as_ref().unwrap().mode, Mode::Broken);
        g.rival_take(2000.0, 1.0);
        assert_eq!(g.rival.as_ref().unwrap().mode, Mode::Dead);
        let (cx, cy) = g.rival.as_ref().unwrap().corpse.unwrap();
        // (The piledriver may have cracked a gas main; its fireball isn't this test's business.)
        g.street.mains.clear();
        g.player = Player::new(cx, cy + 10.0);
        let souls = g.souls;
        let hp = g.player.max_health;
        run(&mut g, 100, Input { use_: true, ..Default::default() });
        assert!(g.rival.is_none(), "absorbed");
        assert!(g.souls > souls + 4);
        assert!(g.player.max_health > hp, "its hunger is yours");
        assert_eq!(g.rivals_beaten, vec!["carrion".to_string()]);
        // It comes back a tier higher.
        g.spawn_rival(Some(RKind::Carrion));
        assert_eq!(g.rival.as_ref().unwrap().tier, 1);
        assert_eq!(g.rival.as_ref().unwrap().title(), "CARRION II");
    }

    #[test]
    fn a_missed_prompt_gets_you_thrown() {
        let mut g = duel(RKind::Paragon);
        let r = g.rival.as_mut().unwrap();
        r.mode = Mode::Open;
        r.body.x = g.player.x + 24.0;
        g.step(&Input { use_: true, ..Default::default() });
        assert!(g.clash.is_some());
        let hp = g.player.health;
        run(&mut g, 40, Input::default());
        assert!(g.clash.is_none(), "it timed out");
        assert!(g.player.health < hp, "shrugged off and thrown");
    }

    #[test]
    fn finish_an_officer_head_first() {
        let mut g = duel(RKind::Paragon);
        g.rival = None;
        let (x, y) = (g.player.x + 16.0, g.player.y);
        let id = g.people.spawn(x, y);
        g.people.list.iter_mut().find(|p| p.id == id).unwrap().dress(super::super::people::Role::Police);
        g.player.facing = 1.0;
        run(&mut g, 2, Input::default());
        assert_eq!(g.takedown_hint(), Some("FINISH"));
        g.step(&Input { use_: true, aim: (1.0, 0.0), ..Default::default() });
        g.step(&Input { punch: true, aim: (1.0, 0.0), ..Default::default() });
        run(&mut g, 60, Input::default());
        let p = g.people.get(id);
        assert!(p.map(|p| !p.alive && p.gone[0]).unwrap_or(true), "spiked");
    }

    #[test]
    fn bulwark_shrugs_off_blows_unless_it_is_open() {
        let mut g = duel(RKind::Bulwark);
        let p0 = g.rival.as_ref().unwrap().pool;
        g.rival_take(1800.0, 1.0);
        let shut = p0 - g.rival.as_ref().unwrap().pool;
        assert!(!g.rival.as_ref().unwrap().is_open(), "1.8 kJ doesn't rock it");
        let r = g.rival.as_mut().unwrap();
        r.mode = Mode::Open;
        let p1 = r.pool;
        g.rival_take(1800.0, 1.0);
        let open = p1 - g.rival.as_ref().unwrap().pool;
        assert!(open > shut * 5.0, "open it before you hit it ({shut} vs {open})");
        // Paragon takes the same blow whole and is rocked by it.
        let mut p = duel(RKind::Paragon);
        let q0 = p.rival.as_ref().unwrap().pool;
        p.rival_take(1800.0, 1.0);
        assert!(q0 - p.rival.as_ref().unwrap().pool > shut * 2.0);
        assert!(p.rival.as_ref().unwrap().is_open());
    }

    #[test]
    fn bulwark_grip_takes_more_breaking_and_squeezes() {
        let mut g = duel(RKind::Bulwark);
        g.force_attack(Attack::Grab);
        for _ in 0..160 {
            g.step(&Input::default());
            if g.player.carried {
                break;
            }
        }
        assert!(g.player.carried, "it caught you");
        let hp = g.player.health;
        // What frees you from the others doesn't free you from it.
        for k in 0..(MASH_TO_ESCAPE * 2) {
            g.step(&Input { use_: k % 2 == 0, ..Default::default() });
        }
        assert!(g.player.carried, "still held after {MASH_TO_ESCAPE} presses");
        assert!(g.player.health < hp, "it squeezes");
        for k in 0..40 {
            g.step(&Input { use_: k % 2 == 0, ..Default::default() });
            if !g.player.carried {
                break;
            }
        }
        assert!(!g.player.carried, "but enough gets you out");
    }

    #[test]
    fn after_the_first_kill_bulwark_comes_and_absorbing_it_steadies_you() {
        let mut g = duel(RKind::Carrion);
        g.rival = None;
        g.wanted.corruption = 0.0;
        assert_eq!(g.pick_kind(None), RKind::Carrion);
        g.rivals_beaten.push("carrion".into());
        assert_eq!(g.pick_kind(None), RKind::Bulwark, "a new face once you've beaten one");
        assert_eq!(g.pick_kind(Some(RKind::Bulwark)), RKind::Blitz, "and the speedster");
        g.rivals_beaten.push("bulwark".into());
        assert_eq!(g.pick_kind(None), RKind::Blitz, "whoever you've beaten least");
        // Its weight: knock-backs land lighter.
        let mut h = duel(RKind::Bulwark);
        h.rivals_beaten.push("bulwark".into());
        h.apply_skills(&std::collections::BTreeMap::new(), true);
        assert!(h.player.poise < 0.7);
        h.knock_you(1000.0, -200.0);
        assert!(h.player.vx < 700.0, "knocked {} not 1000", h.player.vx);
    }

    #[test]
    fn at_the_top_alert_a_second_rival_joins_and_you_fight_the_nearer() {
        let mut g = duel(RKind::Paragon);
        g.rivals_beaten.clear();
        for _ in 0..((TEAM_S / DT) as usize + 30) {
            g.wanted.stars = super::super::wanted::MAX_STARS;
            if let Some(r) = g.rival.as_mut() {
                r.cd = 99.0;
            }
            g.step(&Input::default());
        }
        let a = g.ally.as_ref().expect("a second came");
        assert_ne!(a.kind, RKind::Paragon, "a different one");
        // Bring the second right up to you: it becomes the one you're fighting.
        let second = a.kind;
        let (x, y) = (g.player.x, g.player.y);
        g.ally.as_mut().unwrap().body = Player::new(x + 30.0, y);
        g.rival.as_mut().unwrap().body = Player::new(x - 200.0, y);
        g.step(&Input::default());
        assert_eq!(g.rival.as_ref().unwrap().kind, second, "blows go to the nearer");
        assert_eq!(g.ally.as_ref().unwrap().kind, RKind::Paragon);
        // Kill the nearer: the living one takes the front again.
        g.rival.as_mut().unwrap().pool = 1.0;
        g.rival_take(3000.0, 1.0);
        g.rival_take(3000.0, 1.0);
        assert_eq!(g.rival.as_ref().unwrap().mode, Mode::Dead);
        g.step(&Input::default());
        assert_eq!(g.rival.as_ref().unwrap().kind, RKind::Paragon, "the living one comes forward");
        assert_eq!(g.ally.as_ref().unwrap().mode, Mode::Dead);
    }

    #[test]
    fn only_one_attacks_at_a_time() {
        let mut g = duel(RKind::Paragon);
        g.spawn_ally();
        let (x, y) = (g.player.x, g.player.y);
        g.ally.as_mut().unwrap().body = Player::new(x - 150.0, y);
        g.ally.as_mut().unwrap().cd = 0.0;
        g.force_attack(Attack::Haymaker);
        for _ in 0..30 {
            g.step(&Input::default());
            let busy = |r: &Rival| matches!(r.mode, Mode::Tell(_) | Mode::Strike(_));
            let both = g.rival.as_ref().map(busy).unwrap_or(false) && g.ally.as_ref().map(busy).unwrap_or(false);
            assert!(!both, "two attacks at once");
        }
    }

    #[test]
    fn blitz_blurs_through_you_and_blows_find_nothing() {
        let mut g = duel(RKind::Blitz);
        let hp = g.player.health;
        g.force_attack(Attack::Blur);
        for _ in 0..140 {
            g.step(&Input::default());
        }
        assert!(g.player.health < hp - 10.0, "the passes landed ({hp} -> {})", g.player.health);
        // Hit him while he isn't open: he's somewhere else.
        let r = g.rival.as_mut().unwrap();
        r.mode = Mode::Stalk;
        r.cd = 99.0;
        let (p0, x0) = (r.pool, r.body.x);
        g.rival_take(1500.0, 1.0);
        let r = g.rival.as_ref().unwrap();
        assert!(p0 - r.pool < 3.0, "barely touched ({p0} -> {})", r.pool);
        assert!((r.body.x - x0).abs() > 20.0, "and he's moved");
    }

    #[test]
    fn dodge_as_blitz_passes_and_time_slows_for_your_counter() {
        let mut g = duel(RKind::Blitz);
        g.force_attack(Attack::Blur);
        let mut read = false;
        for _ in 0..200 {
            let r = g.rival.as_ref().unwrap();
            let striking = matches!(r.mode, Mode::Strike(Attack::Blur));
            let dx = g.player.chest().0 - r.chest().0;
            // He's coming at you, a step or two out: dodge.
            let coming = striking && dx.signum() == r.body.vx.signum() && dx.abs() < 45.0;
            g.step(&Input { dodge: coming, ..Default::default() });
            if g.read_t > 0.0 {
                read = true;
                break;
            }
        }
        assert!(read, "read him");
        assert!(g.slow_k() < 0.5, "the world crawls");
        assert!(g.rival.as_ref().unwrap().is_open(), "he's open");
        let p0 = g.rival.as_ref().unwrap().pool;
        g.rival_take(1500.0, 1.0);
        assert!(p0 - g.rival.as_ref().unwrap().pool > 20.0, "and your blow lands");
    }
}
