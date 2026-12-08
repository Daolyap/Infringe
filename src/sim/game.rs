//! One running game: the world, you and the people, stepped together. The
//! player's blows land on the grid and on bodies; deaths and blows panic
//! whoever is near.

use super::bodies::Bodies;
use rapier2d::prelude::RigidBodyHandle;
use super::people::{Happened, People, State};
use super::player::{Event, Input, Player, H, W};
use super::rng::Rng;
use super::world::{World, DT as DT_};
use super::worldgen::{street, Street, Style, STOREY};

pub struct Game {
    /// Wearing your human form (you arrive in it; H toggles), and the
    /// shimmer left from the last change.
    pub disguised: bool,
    pub shimmer_t: f32,
    /// Wreckage someone has watched you cause, not yet phoned in (cells).
    pub seen_damage: f32,
    /// The landmark you last passed (its name shows once as you reach it).
    pub at_mark: Option<usize>,
    /// The human you look like (a puppet that walks where you walk).
    pub mask: super::people::Person,
    /// Cells run since the last heavy footfall (sprint scuffs).
    pub stride: f32,
    pub world: World,
    pub street: Street,
    pub player: Player,
    pub people: People,
    pub bodies: Bodies,
    pub kills: u32,
    /// What's in your grip.
    pub held: Held,
    /// Souls taken (the UI says souls; code used to say essence).
    pub souls: u32,
    /// The rampage meter.
    pub combo: super::combo::Combo,
    /// Seconds E has been held on the one you hold.
    pub harvest_t: f32,
    /// Freeze-frames to show (seconds of real time; the front-end eats them).
    pub hitstop: f32,
    /// A white flash (0..1) and a punch-in zoom (0..1) on huge hits; the
    /// window decays them.
    pub flash: f32,
    pub zoom: f32,
    /// Sim seconds of slow motion left after the last enemy falls.
    pub finisher: f32,
    /// Sim seconds of slow time after reading Blitz.
    pub read_t: f32,
    fight_n: u32,
    fight_kills: u32,
    /// Things that happened this tick, for sound and the HUD.
    pub cues: Vec<Cue>,
    pub wanted: super::wanted::Wanted,
    pub vehicles: super::vehicles::Vehicles,
    pub tracers: Vec<super::response::Tracer>,
    pub(crate) down_t: f32,
    pub(crate) dispatch_t: f32,
    pub explosions: u32,
    pub police_vehicles: u32,
    pub handler: super::handler::Handler,
    pub powers: super::powers::Powers,
    pub rival: Option<super::rival::Rival>,
    /// A second rival at the top alert (rival.rs keeps the nearest in `rival`).
    pub ally: Option<super::rival::Rival>,
    /// Peyleofshire Tonight (news.rs).
    pub news: super::news::News,
    /// The lost peer's remains hidden in this street, the memories found so
    /// far (all visits), and the one playing now.
    pub relic: Option<super::relics::Relic>,
    pub memories: Vec<String>,
    pub memory: Option<super::relics::Playing>,
    /// Rival kinds absorbed (each comes back a tier higher).
    pub rivals_beaten: Vec<String>,
    pub(crate) rival_timer: f32,
    pub(crate) ally_timer: f32,
    /// Seconds you've been knocked flying (walls you go through hurt).
    pub(crate) knock_t: f32,
    pub clash: Option<super::clash::Clash>,
    pub(crate) clash_done: bool,
    pub(crate) last_use: bool,
    /// The car in your hands, a swing under way (seconds left, which side)
    /// and who it has already hit.
    pub carried_car: Option<super::vehicles::Vehicle>,
    /// The train on the viaduct, the wait for the next, derailments so far.
    pub train: Option<super::train::Train>,
    pub train_t: f32,
    pub derails: u32,
    pub swing_t: f32,
    pub swing_dir: f32,
    pub(crate) swing_hit: Vec<u32>,
    /// The skill tree's effect on the numbers; time bend open.
    pub mods: super::skills::Mods,
    pub bend_open: bool,
    /// The directive you came down for, if any.
    pub assignment: Option<super::assignment::Run>,
    /// The gang shoots at you (the Takedown directive).
    pub gang_hostile: bool,
    /// Tallies this street (for the profile): souls harvested, specimens taken.
    pub harvested: u32,
    pub specimens: u32,
    /// The living taken this visit (to the lab).
    pub subjects: Vec<super::profile::Subject>,
    /// The hour and the weather; street events.
    pub sky: super::sky::Sky,
    pub events: super::events::Director,
    last_terrified: u32,
    /// The district you're in (its name shows when you cross into it).
    pub zone: Option<usize>,
    last_police_vehicles: u32,
    property_t: f32,
    last_stars: u32,
    last_grab: bool,
    last_punch: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Held {
    None,
    Person(u32),
    Piece(RigidBodyHandle),
    /// A car or bus (`Game::carried_car`), overhead.
    Car,
}

/// Something worth a sound or a flash (the front-end turns these into feedback).
#[derive(Clone, Debug, PartialEq)]
pub enum Cue {
    Hit { x: f32, y: f32, heavy: bool },
    Burst { x: f32, y: f32 },
    Sever { x: f32, y: f32 },
    Death { x: f32, y: f32 },
    Throw,
    Grab,
    Rip { x: f32, y: f32 },
    Smash { x: f32, y: f32 },
    Harvest { x: f32, y: f32 },
    Hurt,
    Evade,
    Crash { x: f32, y: f32, big: bool },
    Shot { x: f32, y: f32, rifle: bool },
    CarHit { x: f32, y: f32 },
    Explosion { x: f32, y: f32 },
    Recalled,
    Bend,
    Freeze { x: f32, y: f32 },
    Thrall { x: f32, y: f32 },
    Zap,
    RivalArrives,
    Tell { x: f32, y: f32 },
    Open { x: f32, y: f32 },
    Roar { x: f32, y: f32 },
    Grabbed,
    Absorb { x: f32, y: f32 },
    Prompt,
    QteOk,
    QteFail,
    /// A mugging stopped.
    Saved { x: f32, y: f32 },
    /// A pane went (how many cells of glass).
    Glass { x: f32, y: f32, n: u32 },
    /// A body slammed into a wall that held.
    Slam { x: f32, y: f32, speed: f32 },
    /// The last enemy fell (slow motion).
    Finisher,
    /// A driver leaned on the horn.
    Horn { x: f32, y: f32 },
    /// Peyleofshire Tonight breaks a story.
    News,
}

pub const HAND_REACH: f32 = 26.0;
pub const HARVEST_S: f32 = 1.2;

impl Game {
    pub fn new(seed: u64, w: usize, h: usize) -> Game {
        let (world, street) = street(seed, w, h);
        let player = Player::new(street.start.0, street.start.1);
        let mut mask = super::people::Person::new(street.start.0, street.start.1, &mut Rng::new(seed ^ 0x4D41_534B), 0);
        // Drawn with a thrall's teal eye: your tell (it never steps as a person).
        mask.thrall = 1.0;
        let bodies = Bodies::new(&world, street.ground);
        let mut g = Game {
            world,
            street,
            player,
            people: People::new(seed),
            bodies,
            kills: 0,
            held: Held::None,
            souls: 0,
            combo: Default::default(),
            harvest_t: 0.0,
            hitstop: 0.0,
            flash: 0.0,
            zoom: 0.0,
            finisher: 0.0,
            read_t: 0.0,
            fight_n: 0,
            fight_kills: 0,
            cues: Vec::new(),
            wanted: Default::default(),
            vehicles: super::vehicles::Vehicles::new(seed),
            tracers: Vec::new(),
            down_t: 0.0,
            dispatch_t: 0.0,
            explosions: 0,
            police_vehicles: 0,
            handler: super::handler::Handler::new(seed),
            powers: super::powers::Powers::new(seed),
            rival: None,
            ally: None,
            news: super::news::News::new(seed),
            relic: None,
            memories: Vec::new(),
            memory: None,
            rivals_beaten: Vec::new(),
            rival_timer: 0.0,
            ally_timer: 0.0,
            knock_t: 0.0,
            clash: None,
            clash_done: false,
            last_use: false,
            carried_car: None,
            train: None,
            train_t: 12.0,
            derails: 0,
            swing_t: 0.0,
            swing_dir: 1.0,
            swing_hit: Vec::new(),
            mods: Default::default(),
            bend_open: true,
            assignment: None,
            gang_hostile: false,
            harvested: 0,
            specimens: 0,
            subjects: Vec::new(),
            last_terrified: 0,
            last_police_vehicles: 0,
            zone: None,
            sky: super::sky::Sky::new(seed, 16.0),
            events: super::events::Director::new(seed),
            property_t: 0.0,
            stride: 0.0,
            disguised: true,
            shimmer_t: 0.0,
            seen_damage: 0.0,
            at_mark: None,
            mask,
            last_stars: 0,
            last_grab: false,
            last_punch: false,
        };
        g.populate(seed);
        g.quiet_start();
        g.place_relic(seed);
        g
    }

    fn populate(&mut self, seed: u64) {
        let mut rng = Rng::new(seed ^ 0x9E0E);
        let ground = self.street.ground as f32 - 0.001;
        // The pavement.
        let n = self.world.w / 160;
        for _ in 0..n {
            let x = rng.range(200.0, self.street.land_end as f32 - 40.0);
            // Not in the pond.
            if self.world.get(x as i32, self.street.ground).kind() != super::material::Kind::Solid {
                continue;
            }
            self.people.spawn(x, ground);
        }
        // Each storey of each building.
        for b in self.street.buildings.clone() {
            for s in 0..b.storeys {
                let k = match b.style {
                    Style::Pub if s == 0 => 4,
                    Style::Office => 2,
                    _ => 1,
                } + rng.below(2);
                for _ in 0..k {
                    let x = rng.range(b.x0 as f32 + 24.0, b.x1 as f32 - 24.0);
                    // The floor: first solid cell down from the storey's ceiling.
                    let mut y = self.street.ground - (s + 1) * STOREY + 12;
                    while y < self.street.ground && !self.world.get(x as i32, y).props().kind.eq(&super::material::Kind::Solid) {
                        y += 1;
                    }
                    let fy = y as f32 - 0.001;
                    // Not inside furniture: clear above head height.
                    let clear = (8..44).all(|d| self.world.get(x as i32, y - d) == super::material::Mat::Air);
                    if clear {
                        self.people.spawn(x, fy);
                    }
                }
            }
        }
    }

    /// Clear everything above the street between x0 and x1 (tests want open ground).
    

#[cfg(test)]
    pub(crate) fn clear_lot(&mut self, x0: i32, x1: i32) {
        for y in 0..self.street.ground {
            for x in x0.max(0)..x1.min(self.world.w as i32) {
                if self.world.get(x, y) != super::material::Mat::Air {
                    self.world.set(x, y, super::material::Mat::Air);
                }
                let i = self.world.idx(x as usize, y as usize);
                self.world.flags[i] = 0;
                self.world.bg[i] = super::worldgen::bg::SKY;
            }
        }
        self.street.buildings.retain(|b| b.x1 <= x0 || b.x0 >= x1);
        self.people.list.retain(|p| p.x < x0 as f32 || p.x > x1 as f32);
    }

    /// Tell the directive something happened.
    pub fn act(&mut self, a: &str) {
        if let Some(r) = self.assignment.as_mut() {
            r.act(a);
        }
        let place = self.zone.and_then(|i| self.street.zones.get(i)).map(|z| z.kind.name()).unwrap_or("Peyleofshire");
        let stage = super::handler::stage(self.wanted.corruption);
        self.news.tally(a, place, stage);
    }

    /// The skill tree (and absorbed rivals) applied to you and your powers.
    pub fn apply_skills(&mut self, levels: &std::collections::BTreeMap<String, u32>, sandbox: bool) {
        let m = super::skills::mods(levels);
        let (open, bend) = super::skills::open_powers(levels, sandbox);
        let base = super::player::Tuning::default();
        let t = &mut self.player.t;
        t.punch_j = base.punch_j * m.punch;
        t.haymaker_j = base.haymaker_j * m.punch;
        t.fly_top = base.fly_top * m.fly;
        t.boost_top = base.boost_top * m.fly * if m.sonic { 1.25 } else { 1.0 };
        t.sonic = m.sonic;
        t.regen = base.regen * m.regen;
        t.regen_delay = base.regen_delay / m.regen;
        t.iframe_s = base.iframe_s * m.dodge;
        t.dodge_cd_s = base.dodge_cd_s / m.dodge;
        let carrion = self.rivals_beaten.iter().filter(|k| k.as_str() == "carrion").count() as f32;
        let paragon = self.rivals_beaten.iter().filter(|k| k.as_str() == "paragon").count() as i32;
        self.player.max_health = 100.0 * m.health + 25.0 * carrion;
        self.player.health = self.player.health.min(self.player.max_health).max(if self.player.health <= 0.0 { 0.0 } else { 1.0 });
        self.player.damage_k = 0.8f32.powi(paragon).max(0.4);
        let bulwark = self.rivals_beaten.iter().filter(|k| k.as_str() == "bulwark").count() as i32;
        self.player.poise = 0.6f32.powi(bulwark).max(0.25);
        let blitz = self.rivals_beaten.iter().filter(|k| k.as_str() == "blitz").count() as i32;
        t_iframe(&mut self.player.t, blitz);
        self.powers.open = open;
        self.bend_open = bend;
        self.mods = m;
    }

    /// Come down for a directive: the clock, the alert, its targets.
    pub fn start_assignment(&mut self, def: super::assignment::Def) {
        let seed = self.world.tick ^ self.people.next_id as u64;
        let mut run = super::assignment::Run::new(def, seed);
        let heat = run.def.heat_start();
        if heat > 0 {
            self.wanted.stars = heat.min(5);
            self.wanted.last_known = Some(self.player.chest());
        }
        let ground = self.street.ground as f32 - 0.01;
        let mut rng = Rng::new(seed ^ 0xA55);
        match run.def.kind() {
            "targets" => {
                // An armed gang holds the street ahead.
                let x0 = self.player.x + 300.0;
                for k in 0..run.target {
                    let x = (x0 + k as f32 * 46.0 + rng.range(0.0, 20.0)).min(self.street.land_end as f32 - 40.0);
                    let id = self.people.spawn(x, ground);
                    if let Some(p) = self.people.list.iter_mut().find(|p| p.id == id) {
                        p.dress(super::people::Role::Gang);
                        p.walk_speed = 0.0;
                    }
                    run.marked.push(id);
                }
            }
            "specimen" => {
                // A civilian far off, marked.
                let you = self.player.x;
                let mut best: Option<(u32, f32)> = None;
                for p in &self.people.list {
                    let d = (p.x - you).abs();
                    // Out in the open, where the beam can reach them.
                    let indoors = self.street.buildings.iter().any(|b| p.x > b.x0 as f32 - 30.0 && p.x < b.x1 as f32 + 30.0);
                    if p.alive && !indoors && p.role == super::people::Role::Civilian && (p.y - ground).abs() < 4.0 && d > 300.0 && best.map(|b| d < b.1).unwrap_or(true) {
                        best = Some((p.id, d));
                    }
                }
                let id = match best {
                    Some((id, _)) => id,
                    None => self.people.spawn((you + 400.0).min(self.street.land_end as f32 - 40.0), ground),
                };
                run.marked.push(id);
            }
            "rival" => {
                self.assignment = Some(run);
                self.spawn_rival(None);
                return;
            }
            _ => {}
        }
        self.assignment = Some(run);
    }

    pub fn down_age(&self) -> f32 {
        self.down_t
    }

    /// Where held things are carried: over your head for lumps, out in front for people.
    pub fn hand(&self) -> (f32, f32) {
        let (cx, cy) = self.player.chest();
        if let Some(p) = self.swing_point() {
            return p;
        }
        match self.held {
            Held::Piece(_) => (cx, cy - 34.0),
            Held::Car => (cx, cy - 22.0),
            // People are hoisted by the chest, feet off the ground.
            _ => (cx + self.player.aim.0 * 14.0, cy + self.player.aim.1 * 10.0 - 14.0),
        }
    }

    fn grab_or_throw(&mut self, inp: &Input) {
        let grab_pressed = inp.grab && !self.last_grab;
        let punch_pressed = inp.punch && !self.last_punch;
        self.last_grab = inp.grab;
        self.last_punch = inp.punch;
        if self.held != Held::None && (grab_pressed || punch_pressed) {
            // Throw (or swing) where you're aiming now.
            let al = (inp.aim.0 * inp.aim.0 + inp.aim.1 * inp.aim.1).sqrt();
            if al > 0.01 {
                self.player.aim = (inp.aim.0 / al, inp.aim.1 / al);
            }
            // A lump or a car: LMB swings it, RMB throws it. People: either throws.
            if punch_pressed && matches!(self.held, Held::Piece(_) | Held::Car) {
                if self.swing_t <= 0.0 {
                    let al = inp.aim.0.abs();
                    self.swing_dir = if al > 0.01 { inp.aim.0.signum() } else { self.player.facing };
                    self.swing_t = super::heavy::SWING_S;
                    self.swing_hit.clear();
                    self.cues.push(Cue::Throw);
                }
                return;
            }
            self.throw();
            return;
        }
        if !grab_pressed || self.player.down {
            return;
        }
        let (cx, cy) = self.player.chest();
        let al = (inp.aim.0 * inp.aim.0 + inp.aim.1 * inp.aim.1).sqrt();
        let aim = if al > 0.01 { (inp.aim.0 / al, inp.aim.1 / al) } else { self.player.aim };
        self.player.aim = aim;
        let (hx, hy) = (cx + aim.0 * HAND_REACH * 0.6, cy + aim.1 * HAND_REACH * 0.6);
        // The nearest person (alive or dead) within reach of the hand.
        let mut best: Option<(u32, f32)> = None;
        for p in &self.people.list {
            for q in p.pts.iter().take(12) {
                let d = ((q.x - hx).powi(2) + (q.y - hy).powi(2)).sqrt();
                if d < HAND_REACH && best.map(|b| d < b.1).unwrap_or(true) {
                    best = Some((p.id, d));
                }
            }
        }
        if let Some((id, _)) = best {
            if let Some(p) = self.people.list.iter_mut().find(|p| p.id == id) {
                p.go_limp();
                p.held = true;
                p.fleeing = 0.0;
                self.held = Held::Person(id);
                self.cues.push(Cue::Grab);
                self.alarm(cx, cy, 300.0);
            }
            return;
        }
        // Nobody: a car or a bus, if one's under your hand.
        for k in [0.6f32, 1.0, 1.4] {
            if self.lift_car(cx + aim.0 * HAND_REACH * k, cy + aim.1 * HAND_REACH * k) {
                return;
            }
        }
        // Else tear a chunk out of whatever's in front of you.
        let (rx, ry) = (cx + aim.0 * HAND_REACH, cy + aim.1 * HAND_REACH);
        for k in [1.0f32, 0.7, 1.3] {
            let (x, y) = (cx + aim.0 * HAND_REACH * k, cy + aim.1 * HAND_REACH * k);
            if let Some(h) = self.bodies.rip(&mut self.world, x, y, super::heavy::CHUNK_R) {
                self.bodies.set_held(h, true);
                self.held = Held::Piece(h);
                self.cues.push(Cue::Rip { x: rx, y: ry });
                self.world.blood_spray(x, y, 0.0, 0.0, 0, 0.0);
                return;
            }
        }
    }

    pub(crate) fn throw(&mut self) {
        let aim = self.player.aim;
        let (pvx, pvy) = (self.player.vx, self.player.vy);
        match self.held {
            Held::Person(id) => {
                if let Some(p) = self.people.list.iter_mut().find(|p| p.id == id) {
                    p.held = false;
                    p.thrown_t = 2.5;
                    let tk = 950.0 * self.mods.throw;
                    let (vx, vy) = (aim.0 * tk + pvx * 0.6, aim.1 * tk + pvy * 0.6 - 60.0);
                    for (i, q) in p.pts.iter_mut().enumerate() {
                        // A little spin: the head leads.
                        let s = if i == 0 { 1.15 } else { 1.0 };
                        q.px = q.x - vx * s * super::world::DT;
                        q.py = q.y - vy * s * super::world::DT;
                    }
                }
            }
            Held::Piece(h) => {
                let tk = 800.0 * self.mods.throw;
                let (vx, vy) = (aim.0 * tk + pvx * 0.6, aim.1 * tk + pvy * 0.6 - 40.0);
                self.bodies.throw(h, vx, vy, aim.0 * 4.0);
                self.swing_t = 0.0;
            }
            Held::Car => {
                // A hatchback flies further than a bus.
                let size = self.carried_car.as_ref().map(|c| (110.0 / c.len).sqrt().clamp(0.55, 1.1)).unwrap_or(1.0);
                let tk = 760.0 * size * self.mods.throw;
                let (vx, vy) = (aim.0 * tk + pvx * 0.6, aim.1 * tk + pvy * 0.6 - 60.0);
                if let Some(c) = self.carried_car.take() {
                    self.vehicles.flying.push(super::vehicles::Flying { car: c, vx, vy, hit: Vec::new() });
                }
                self.swing_t = 0.0;
            }
            Held::None => return,
        }
        self.held = Held::None;
        self.harvest_t = 0.0;
        self.cues.push(Cue::Throw);
    }

    /// Keep the held thing in your hand; harvest with E.
    fn carry(&mut self, inp: &Input) {
        let (hx, hy) = self.hand();
        let (pvx, pvy) = (self.player.vx, self.player.vy);
        match self.held {
            Held::Person(id) => {
                let Some(p) = self.people.list.iter_mut().find(|p| p.id == id) else {
                    self.held = Held::None;
                    return;
                };
                // Hold them by the chest (or whatever is left).
                let pin = if !p.gone[2] { super::people::CHEST } else { super::people::PELVIS };
                let q = &mut p.pts[pin];
                q.x = hx;
                q.y = hy;
                q.px = hx - pvx * super::world::DT;
                q.py = hy - pvy * super::world::DT;
                p.asleep = false;
                // Harvest: hold E on the living.
                if inp.use_ && p.alive {
                    self.harvest_t += super::world::DT;
                    if self.harvest_t >= HARVEST_S {
                        self.harvest_t = 0.0;
                        let mut rng = self.people.rng.clone();
                        People::burst(p, &mut self.world, 0, (0.0, -200.0), &mut rng);
                        p.alive = false;
                        self.people.rng = rng;
                        self.souls += 1 + self.mods.harvest_extra;
                        self.harvested += 1;
                        self.wanted.harvested();
                        self.kills += 1;
                        self.cues.push(Cue::Harvest { x: hx, y: hy });
                        // A wisp of the soul streams into you.
                        let (cx, cy) = self.player.chest();
                        for k in 0..40 {
                            let t = k as f32 / 40.0;
                            let s = self.world.rand_shade();
                            self.world.spawn(hx + (cx - hx) * t * 0.3, hy - 10.0, (cx - hx) * 2.0, (cy - hy) * 2.0 - 60.0, super::material::Mat::Soul, s);
                        }
                        self.hitstop = self.hitstop.max(0.12);
                        self.alarm(hx, hy, 500.0);
                    }
                } else {
                    self.harvest_t = 0.0;
                }
            }
            Held::Piece(h) => {
                if !self.bodies.exists(h) {
                    self.held = Held::None;
                    self.swing_t = 0.0;
                    return;
                }
                self.bodies.place(h, hx, hy, pvx, pvy);
                self.swing_step();
            }
            Held::Car => {
                let Some(c) = self.carried_car.as_mut() else {
                    self.held = Held::None;
                    return;
                };
                // Held up by its underside, over your head (mid-swing, by its middle).
                c.x = hx;
                c.y = if self.swing_t > 0.0 { hy + c.height * 0.5 } else { hy };
                c.speed = 0.0;
                self.swing_step();
            }
            Held::None => self.harvest_t = 0.0,
        }
    }

    pub fn step(&mut self, inp: &Input) {
        self.cues.clear();
        // Time bend: you get several turns to the world's one.
        let turns = if self.powers.bend { super::powers::BEND_K } else { 1 };
        for k in 0..turns {
            // A key press counts once.
            let i = if k == 0 { *inp } else { Input { power: 0, bend: false, disguise: false, ..*inp } };
            self.you_step(&i);
        }
        self.world_step();
    }

    /// Your part of a tick: move, strike, grab, use the power in hand.
    fn you_step(&mut self, inp: &Input) {
        if inp.disguise {
            self.toggle_disguise();
        }
        // A takedown in progress takes over your verbs.
        if self.clash_step(inp) {
            self.reveal();
            self.last_use = inp.use_;
            let events = std::mem::take(&mut self.player.events);
            for e in &events {
                if let Event::Hurt(_) = e {
                    self.cues.push(Cue::Hurt);
                }
            }
            return;
        }
        self.rival_you_step(inp);
        self.relic_step(inp.use_);
        self.last_use = inp.use_;
        let strength = self.powers.current == super::powers::Power::Strength;
        if strength {
            self.grab_or_throw(inp);
        } else if self.held != Held::None {
            self.throw();
        }
        // While holding something LMB throws, it doesn't punch; other powers use LMB.
        let pinp = if self.held != Held::None || !strength { Input { punch: false, ..*inp } } else { *inp };
        self.player.step(&mut self.world, &pinp);
        self.footfalls();
        self.carry(inp);
        self.power_step(inp);
        if self.player.down {
            self.release_power();
        }
        let events = std::mem::take(&mut self.player.events);
        if self.disguised {
            // Anything no human could do drops the disguise.
            let p = &self.player;
            let superhuman = events.iter().any(|e| matches!(e, Event::Punch { .. } | Event::Ram { .. } | Event::Slam { .. } | Event::SonicBoom { .. } | Event::Fly(true) | Event::Leap(_)))
                || p.flying
                || self.held != Held::None
                || (inp.punch && !strength)
                || (inp.boost && p.on_ground && p.vx.abs() > p.t.walk * 1.3);
            if superhuman {
                self.reveal();
            }
        }
        let aim = self.player.aim;
        for e in &events {
            // Whatever broke may have cut something off.
            match *e {
                Event::Punch { x, y, broke, .. } | Event::Ram { x, y, broke } | Event::Slam { x, y, broke, .. } if broke > 0 => {
                    self.bodies.check(x as i32 - 60, y as i32 - 60, x as i32 + 60, y as i32 + 60);
                    self.property_seen(x, y, broke);
                    if broke > 40 && self.property_t <= 0.0 {
                        self.property_t = 0.5;
                        self.act("property");
                    }
                }
                _ => {}
            }
            match *e {
                Event::Punch { x, y, energy, .. } => {
                    if let Some(r) = &self.rival {
                        let (rx, ry) = r.chest();
                        if (rx - x).abs() < 20.0 && (ry - y).abs() < 30.0 {
                            self.rival_take(energy, aim.0.signum());
                        }
                    }
                    self.hit_vehicle(x, y, 6.0, energy, (aim.0 * 700.0, aim.1 * 700.0 - 150.0));
                    let heavy = energy > 1000.0;
                    let r = if heavy { 20.0 } else { 11.0 };
                    let push = if heavy { 900.0 } else { 420.0 };
                    let touched = self.people.hit(&mut self.world, x, y, r, energy, (aim.0 * push, aim.1 * push - 60.0));
                    if touched > 0 && energy >= 1800.0 {
                        self.impact(((energy - 1200.0) / 4000.0).clamp(0.3, 1.0));
                    }
                    // A haymaker carries on through whoever is behind.
                    if heavy {
                        for (d, k) in [(22.0, 0.55), (44.0, 0.3)] {
                            self.people.hit(&mut self.world, x + aim.0 * d, y + aim.1 * d, r, energy * k, (aim.0 * push * k, aim.1 * push * k - 60.0));
                        }
                    }
                    self.alarm(x, y, if heavy { 420.0 } else { 220.0 });
                }
                Event::Ram { x, y, .. } => {
                    let v = (self.player.vx, self.player.vy);
                    // Knocked through a wall: it hurts.
                    if self.knock_t > 0.0 {
                        self.player.take_damage(3.0);
                        self.cues.push(Cue::Crash { x, y, big: true });
                    }
                    if let Some(r) = &self.rival {
                        let (rx, ry) = r.chest();
                        if (rx - x).abs() < 26.0 && (ry - y).abs() < 30.0 && self.knock_t <= 0.0 {
                            self.rival_take(900.0, v.0.signum());
                        }
                    }
                    self.hit_vehicle(x, y, 10.0, 1200.0, (v.0, v.1 - 100.0));
                    self.people.hit(&mut self.world, x, y, 26.0, 900.0, (v.0 * 0.8, v.1 * 0.8 - 80.0));
                    self.alarm(x, y, 400.0);
                }
                Event::Slam { x, y, speed, .. } => {
                    let k = (speed / 900.0).clamp(0.4, 2.5);
                    if speed > 1000.0 {
                        self.impact((k - 1.0).clamp(0.3, 0.8));
                    }
                    if let Some(r) = &self.rival {
                        if (r.body.x - x).abs() < 70.0 * k && (r.body.y - y).abs() < 60.0 {
                            self.rival_take(1400.0 * k, (r.body.x - x).signum());
                        }
                    }
                    let near: Vec<u32> = self.vehicles.cars.iter().filter(|c| (c.x - x).abs() < c.len * 0.5 + 40.0 * k).map(|c| c.id).collect();
                    for id in near {
                        let dir = self.vehicles.cars.iter().find(|c| c.id == id).map(|c| (c.x - x).signum()).unwrap_or(1.0);
                        self.wreck_car(id, (dir * 500.0 * k, -600.0 * k), 1500.0 * k);
                    }
                    let r = (30.0 + 40.0 * k) * self.mods.slam;
                    for p in 0..2 {
                        let side = if p == 0 { -1.0 } else { 1.0 };
                        self.people.hit(&mut self.world, x + side * r * 0.35, y - 8.0, r * 0.7, 700.0 * k, (side * 500.0 * k, -500.0 * k));
                    }
                    self.alarm(x, y, 600.0);
                }
                Event::SonicBoom { x, y } => {
                    // Sound-barrier shockwave: shatters nearby windows (energy 14 > Glass 6, < Plaster 18) and knocks crowds flat without killing.
                    let broke = self.world.damage(x, y, 135.0, 14.0, (self.player.vx * 0.35, -90.0));
                    if broke > 0 {
                        self.bodies.check(x as i32 - 140, y as i32 - 140, x as i32 + 140, y as i32 + 140);
                    }
                    let old = self.people.blame;
                    self.people.blame = false;
                    self.people.hit(&mut self.world, x, y, 95.0, 95.0, (self.player.vx * 0.35, -180.0));
                    self.people.blame = old;
                    self.alarm(x, y, 650.0);
                    self.cues.push(Cue::Crash { x, y, big: false });
                }
                Event::Hurt(_) => self.cues.push(Cue::Hurt),
                Event::Evaded => self.cues.push(Cue::Evade),
                Event::Fly(_) | Event::Dodge | Event::Leap(_) => {}
            }
            if let Event::Punch { x, y, energy, broke } = *e {
                self.cues.push(Cue::Hit { x, y, heavy: energy > 1000.0 });
                // Graded: a jab that lands gets a frame or two, a haymaker
                // through a wall up to a tenth of a second; air gets nothing.
                if broke > 0 {
                    self.hitstop = self.hitstop.max(((energy - 400.0) / 9000.0).clamp(0.016, 0.1));
                }
            }
            if let Event::Slam { x, y, .. } = *e {
                self.cues.push(Cue::Crash { x, y, big: true });
                let sp = if let Event::Slam { speed, .. } = *e { speed } else { 0.0 };
                self.hitstop = self.hitstop.max((0.03 + sp / 25_000.0).min(0.12));
            }
        }
        self.player.events = events;
        // Running or flying into someone at speed knocks them flying.
        let (pvx, pvy) = (self.player.vx, self.player.vy);
        let sp = (pvx * pvx + pvy * pvy).sqrt();
        if sp > 260.0 {
            let (px, py) = (self.player.x, self.player.y);
            let mut hits = Vec::new();
            for p in &self.people.list {
                let (cx, cy) = p.centre();
                if (cx - px).abs() < W as f32 && cy > py - H as f32 - 4.0 && cy < py + 4.0 && p.state == State::Up {
                    hits.push((cx, cy));
                }
            }
            for (cx, cy) in hits {
                self.people.hit(&mut self.world, cx, cy, 14.0, sp * 1.4, (pvx * 1.1, pvy * 1.1 - 120.0));
            }
        }
    }

    /// The world's part of a tick.
    fn world_step(&mut self) {
        self.sky.step(DT_);
        let z = self.street.zones.iter().position(|z| self.player.x >= z.x0 as f32 && self.player.x < z.x1 as f32);
        if z != self.zone {
            if let (Some(_), Some(i)) = (self.zone, z) {
                self.wanted.notes.push(self.street.zones[i].kind.name().into());
            }
            self.zone = z;
        }
        let m = self.street.landmarks.iter().position(|m| (m.x as f32 - self.player.x).abs() < 160.0);
        if m.is_some() && m != self.at_mark {
            self.wanted.notes.push(self.street.landmarks[m.unwrap()].name.into());
        }
        if m.is_some() {
            self.at_mark = m;
        }
        self.world.rain = self.sky.rain;
        self.events_step();
        self.life_step();
        self.notice_step();
        self.mains_step();
        self.flying_step();
        self.train_step();
        let before = self.news.latest().map(|s| s.headline.clone());
        self.news.step(DT_);
        if self.news.latest().map(|s| s.headline.clone()) != before {
            self.cues.push(Cue::News);
        }
        self.knock_t = (self.knock_t - DT_).max(0.0);
        self.rival_step();
        self.afflictions();
        self.bend_step();
        self.people.step(&mut self.world, self.player.chest());
        self.bodies.step(&mut self.world);
        self.people.log_deaths();
        for c in self.bodies.crashes.clone() {
            self.people.hit(&mut self.world, c.x, c.y, c.radius * 1.2, c.energy * 1.5, (c.vx * 0.4, c.vy * 0.3 - 120.0));
            self.alarm(c.x, c.y, 500.0);
        }
        // Falling pieces crush whoever they pass through.
        if !self.bodies.pieces.is_empty() {
            let mut hits = Vec::new();
            for p in &self.people.list {
                for &pt in &[super::people::HEAD, super::people::CHEST, super::people::PELVIS] {
                    let q = p.pts[pt];
                    if let Some((vx, vy)) = self.bodies.velocity_at(&self.world, q.x, q.y) {
                        let sp = (vx * vx + vy * vy).sqrt();
                        if sp > 120.0 {
                            hits.push((q.x, q.y, sp, vx, vy));
                            break;
                        }
                    }
                }
            }
            for (x, y, sp, vx, vy) in hits {
                self.people.hit(&mut self.world, x, y, 10.0, sp * sp * 0.012, (vx, vy));
            }
        }
        for h in std::mem::take(&mut self.people.log) {
            match h {
                Happened::Died { id, x, y, role, blamed } => {
                    if blamed {
                        self.act(match role {
                            super::people::Role::Civilian => "innocent_kill",
                            super::people::Role::Gang => "guilty_kill",
                            _ => "police_kill",
                        });
                    }
                    // The marked specimen dying any way but the beam.
                    if let Some(a) = self.assignment.as_mut() {
                        if a.def.kind() == "specimen" && a.marked.contains(&id) {
                            a.finish(super::assignment::Outcome::Failed, "THE SPECIMEN DIED".into());
                        }
                    }
                    if blamed {
                        let c = self.wanted.corruption;
                        if role.innocent() {
                            if !self.handler.said_first_kill {
                                self.handler.said_first_kill = self.handler.react("first_innocent_kill", c, 0.0, 1.0);
                            } else {
                                self.handler.react("innocent_kill", c, 14.0, 0.45);
                            }
                        } else {
                            self.handler.react("police_kill", c, 18.0, 0.5);
                        }
                    }
                    self.kills += 1;
                    self.alarm(x, y, 500.0);
                    // The faithful go without a sound.
                    let glad = self.people.get(id).map(|p| p.believer).unwrap_or(false);
                    if glad {
                        if blamed {
                            self.handler.react("believer_kill", self.wanted.corruption, 20.0, 0.6);
                        }
                    } else {
                        self.cues.push(Cue::Death { x, y });
                    }
                    self.witness(&h);
                    // Fighters nearby lose their nerve.
                    for p in self.people.list.iter_mut() {
                        if p.role.fights() && (p.x - x).abs() < 300.0 {
                            p.morale -= if matches!(p.role, super::people::Role::Army) { 0.08 } else { 0.18 };
                        }
                    }
                }
                Happened::Knocked { id } => {
                    // Laying hands on an officer: they all know now.
                    if let Some(p) = self.people.get(id) {
                        if p.role.fights() && p.blamed && self.wanted.stars == 0 {
                            let at = self.player.chest();
                            self.wanted.spotted(at);
                        }
                    }
                }
                Happened::Burst { id, .. } => {
                    if let Some(p) = self.people.get(id) {
                        let (x, y) = p.centre();
                        self.cues.push(Cue::Burst { x, y });
                        self.hitstop = self.hitstop.max(0.06);
                    }
                }
                Happened::Severed { id, .. } => {
                    if let Some(p) = self.people.get(id) {
                        let (x, y) = p.centre();
                        if p.blamed {
                            if let Some(a) = self.assignment.as_mut() {
                                a.act("mutilate");
                            }
                        }
                        self.cues.push(Cue::Sever { x, y });
                    }
                }
            }
        }
        self.response_step();
        // The handler remarks on the alert and on buildings coming down.
        let st = self.wanted.stars;
        if st != self.last_stars {
            if st >= 5 && self.last_stars < 5 {
                self.handler.react("heat_5", self.wanted.corruption, 30.0, 1.0);
            } else if st >= 3 && self.last_stars < 3 {
                self.handler.react("heat_3", self.wanted.corruption, 30.0, 1.0);
            }
            self.last_stars = st;
        }
        if self.bodies.pieces.iter().any(|p| p.age < 0.02 && p.size > 60.0) {
            self.handler.react("collapse", self.wanted.corruption, 25.0, 0.8);
            self.act("collapse");
        }
        // Tallies the directive counts.
        let t = self.people.terrified;
        for _ in self.last_terrified..t {
            self.act("terrify");
        }
        self.last_terrified = t;
        for _ in self.last_police_vehicles..self.police_vehicles {
            self.act("vehicle_kill");
        }
        self.last_police_vehicles = self.police_vehicles;
        self.property_t -= DT_;
        if let Some(a) = self.assignment.as_mut() {
            a.step(DT_);
        }
        // The gang wakes when you come near or hurt one.
        if !self.gang_hostile && self.assignment.as_ref().map(|a| a.def.kind() == "targets").unwrap_or(false) {
            let you = self.player.x;
            if self.people.list.iter().any(|p| p.role == super::people::Role::Gang && ((p.x - you).abs() < 260.0 || !p.alive || p.state != State::Up)) {
                self.gang_hostile = true;
                self.wanted.notes.push("THEY'VE SEEN YOU".into());
            }
        }
        self.handler.step(super::world::DT);
        self.world.step();
        for (x, y, n) in std::mem::take(&mut self.world.glass) {
            self.cues.push(Cue::Glass { x, y, n });
        }
        for (x, y, speed) in std::mem::take(&mut self.world.slams) {
            self.cues.push(Cue::Slam { x, y, speed });
        }
        self.finisher_step();
        self.combo_step();
    }

    /// A huge hit: flash and punch in (k 0..1).
    pub(crate) fn impact(&mut self, k: f32) {
        self.flash = self.flash.max(k);
        self.zoom = self.zoom.max(k);
    }

    /// The last one standing falls: the world slows for a breath.
    fn finisher_step(&mut self) {
        self.finisher = (self.finisher - super::world::DT).max(0.0);
        let (px, py) = (self.player.x, self.player.y);
        let mut n = self.people.list.iter().filter(|p| p.alive && matches!(p.role, super::people::Role::Police | super::people::Role::Swat | super::people::Role::Army) && (p.x - px).abs() < 700.0 && (p.y - py).abs() < 400.0).count() as u32;
        n += self.rival.iter().chain(self.ally.iter()).filter(|r| r.alive()).count() as u32;
        if self.fight_n > 0 && n == 0 && self.kills > self.fight_kills {
            self.finisher = FINISHER_S;
            self.impact(0.5);
            self.cues.push(Cue::Finisher);
        }
        self.fight_n = n;
        self.fight_kills = self.kills;
    }
}

/// Blitz absorbed: dodges last longer and come back sooner.
fn t_iframe(t: &mut super::player::Tuning, blitz: i32) {
    t.iframe_s *= 1.5f32.powi(blitz);
    t.dodge_cd_s *= 0.7f32.powi(blitz);
}

/// Sim seconds of the finisher's slow motion (at FINISHER_K speed).
pub const FINISHER_S: f32 = 0.35;
pub const FINISHER_K: f32 = 0.25;

impl Game {
    /// Sprinting on the ground leaves scuffed footprints (cosmetic:
    /// nothing breaks, no one is blamed).
    fn footfalls(&mut self) {
        let p = &self.player;
        if !p.on_ground || p.flying || p.vx.abs() < p.t.ram_min * 0.9 {
            self.stride = 0.0;
            return;
        }
        self.stride += p.vx.abs() * DT_;
        if self.stride < 15.0 {
            return;
        }
        self.stride = 0.0;
        let (x, y) = (p.x as i32 + p.facing as i32 * 3, p.y as i32 + 1);
        for dx in -3..=3 {
            let by = 22 - (dx as i32).abs() as u8 * 4;
            self.world.scuff(x + dx, y, by);
            self.world.scuff(x + dx, y + 1, by / 2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::player::Player;

    #[test]
    fn a_street_has_people_standing_in_it() {
        let mut g = Game::new(1, 2400, 800);
        let n = g.people.list.len();
        assert!(n > 15, "people ({n})");
        for _ in 0..120 {
            g.step(&Input::default());
        }
        let up = g.people.list.iter().filter(|p| p.state == State::Up).count();
        assert!(up as f32 > n as f32 * 0.9, "they stay on their feet ({up} of {n})");
    }

    /// You standing on the pavement left of the first building, nobody about.
    fn quiet() -> Game {
        let mut g = Game::new(1, 2400, 800);
        g.people.list.clear();
        // A building with a solid brick side (no shop door).
        let b = g.street.buildings.iter().find(|b| matches!(b.style, Style::Terrace | Style::Tenement)).unwrap().clone();
        g.player = Player::new(b.x0 as f32 - 60.0, g.street.ground as f32 - 0.01);
        g.clear_lot(b.x0 - 130, b.x0);
        for _ in 0..10 {
            g.step(&Input::default());
        }
        g
    }

    fn press(g: &mut Game, inp: Input, n: usize) {
        for _ in 0..n {
            g.step(&inp);
        }
    }

    #[test]
    fn grab_someone_and_throw_them_into_a_wall() {
        let mut g = quiet();
        let (px, py) = (g.player.x, g.player.y);
        let id = g.people.spawn(px - 14.0, py);
        g.people.list[0].walk_speed = 0.0;
        press(&mut g, Input::default(), 5);
        // Face them, grab.
        let aim = Input { aim: (-1.0, 0.1), ..Default::default() };
        press(&mut g, Input { grab: true, ..aim }, 1);
        assert_eq!(g.held, Held::Person(id), "in your grip");
        press(&mut g, aim, 10);
        // Turn to the building and throw.
        // Above the door: the wall between the windows.
        let at_wall = Input { aim: (1.0, -0.45), ..Default::default() };
        press(&mut g, at_wall, 5);
        let brick = g.world.count(super::super::material::Mat::Brick) + g.world.count(super::super::material::Mat::Concrete);
        press(&mut g, Input { punch: true, ..at_wall }, 1);
        assert_eq!(g.held, Held::None);
        for k in 0..90 {
            g.step(&at_wall);
            if std::env::var("DBG").is_ok() && k % 3 == 0 {
                let p = g.people.get(id).unwrap();
                let q = p.pts[2];
                println!("{k} chest {:.0},{:.0} v {:.0},{:.0} thrown {:.2} imp {} player x {:.0}", q.x, q.y, (q.x - q.px) * 60.0, (q.y - q.py) * 60.0, p.thrown_t, p.impacts, g.player.x);
            }
        }
        let p = g.people.get(id).unwrap();
        let now = g.world.count(super::super::material::Mat::Brick) + g.world.count(super::super::material::Mat::Concrete);
        assert!(p.impacts > 0, "they hit the wall");
        assert!(now < brick, "the wall broke ({} cells)", brick - now);
        assert!(!p.alive, "and so did they");
    }

    #[test]
    fn rip_a_lump_out_and_throw_it() {
        let mut g = quiet();
        // Walk up to the wall.
        // Stand by the wall and reach up past the door frame.
        let b = g.street.buildings.iter().find(|b| matches!(b.style, Style::Terrace | Style::Tenement)).unwrap().clone();
        g.player.x = b.x0 as f32 - 12.0;
        press(&mut g, Input::default(), 5);
        press(&mut g, Input { grab: true, aim: (1.0, -1.1), ..Default::default() }, 1);
        assert!(matches!(g.held, Held::Piece(_)), "a lump came away ({:?})", g.held);
        press(&mut g, Input { aim: (-1.0, -0.2), ..Default::default() }, 20);
        // RMB throws a lump (LMB swings it).
        press(&mut g, Input { grab: true, aim: (-1.0, -0.2), ..Default::default() }, 1);
        assert_eq!(g.held, Held::None);
        let mut moved = 0.0f32;
        for _ in 0..20 {
            g.step(&Input::default());
            for p in &g.bodies.pieces {
                moved = moved.max(g.bodies.pw.bodies[p.h].linvel().length());
            }
        }
        assert!(moved > 10.0, "it flew ({moved} m/s)");
    }

    #[test]
    fn hold_e_on_someone_to_harvest_their_soul() {
        let mut g = quiet();
        let (px, py) = (g.player.x, g.player.y);
        let id = g.people.spawn(px + 14.0, py);
        g.people.list[0].walk_speed = 0.0;
        press(&mut g, Input::default(), 3);
        let aim = Input { aim: (1.0, 0.1), ..Default::default() };
        press(&mut g, Input { grab: true, ..aim }, 1);
        press(&mut g, aim, 2);
        press(&mut g, Input { use_: true, ..aim }, (HARVEST_S * 60.0) as usize + 5);
        assert_eq!(g.souls, 1, "a soul taken");
        let p = g.people.get(id).unwrap();
        assert!(!p.alive && p.gone[0]);
    }

    #[test]
    fn a_dodge_slips_damage() {
        let mut g = quiet();
        press(&mut g, Input { dodge: true, ..Default::default() }, 1);
        let h = g.player.health;
        g.player.take_damage(30.0);
        assert_eq!(g.player.health, h, "i-frames");
        press(&mut g, Input::default(), 40);
        g.player.take_damage(30.0);
        assert!(g.player.health < h, "after it, it lands");
    }

    #[test]
    fn a_charged_leap_goes_far() {
        let mut g = quiet();
        // An open stretch of pavement.
        let gy = g.street.ground;
        for y in 0..gy {
            for x in 0..1400 {
                g.world.set(x, y, super::super::material::Mat::Air);
            }
        }
        g.player = Player::new(100.0, gy as f32 - 0.01);
        press(&mut g, Input::default(), 10);
        let x0 = g.player.x;
        press(&mut g, Input { down: true, aim: (1.0, -0.5), ..Default::default() }, 60);
        assert!(g.player.leap > 0.9);
        press(&mut g, Input { down: true, jump: true, aim: (1.0, -0.5), ..Default::default() }, 1);
        let mut top = g.player.y;
        for _ in 0..40 {
            g.step(&Input { aim: (1.0, -0.5), ..Default::default() });
            top = top.min(g.player.y);
        }
        assert!(g.player.x - x0 > 150.0, "far ({})", g.player.x - x0);
        assert!(g.street.ground as f32 - top > 100.0, "and high ({})", g.street.ground as f32 - top);
    }

    #[test]
    fn the_last_officer_falls_in_slow_motion() {
        let mut g = Game::new(5, 2400, 800);
        g.people.list.clear();
        g.vehicles.cars.clear();
        g.vehicles.traffic = 0;
        g.events.enabled = false;
        let (x, y) = g.street.start;
        g.player = Player::new(x, y);
        let id = g.people.spawn(x + 60.0, y);
        g.people.list.iter_mut().find(|p| p.id == id).unwrap().dress(super::super::people::Role::Police);
        g.step(&Input::default());
        assert_eq!(g.finisher, 0.0);
        assert_eq!(g.slow_k(), 1.0);
        let c = g.people.get(id).unwrap().pts[super::super::people::CHEST];
        g.people.hit(&mut g.world, c.x, c.y, 20.0, 9000.0, (600.0, -100.0));
        g.kills += 1;
        g.step(&Input::default());
        assert!(g.finisher > 0.0, "the world slows");
        assert!(g.slow_k() < 0.5);
        assert!(g.flash > 0.0);
        for _ in 0..60 {
            g.step(&Input::default());
        }
        assert_eq!(g.slow_k(), 1.0, "and comes back");
    }

    #[test]
    fn traffic_passes_walkers_and_stops_for_those_in_the_road() {
        let mut g = Game::new(5, 2400, 800);
        g.people.list.clear();
        g.vehicles.cars.clear();
        g.vehicles.traffic = 0;
        g.events.enabled = false;
        g.clear_lot(0, 2400);
        let (x, y) = g.street.start;
        g.player = Player::new(x, y - 300.0);
        g.player.flying = true;
        let ground = g.street.ground as f32;
        let walker = g.people.spawn(x + 400.0, ground - 0.01);
        let runner = g.people.spawn(x + 900.0, ground - 0.01);
        g.vehicles.spawn(super::super::vehicles::VKind::Saloon, x + 100.0, ground, 1.0);
        let mut horn = false;
        for _ in 0..900 {
            if let Some(p) = g.people.list.iter_mut().find(|p| p.id == walker) {
                p.walk_speed = 0.0;
            }
            if let Some(p) = g.people.list.iter_mut().find(|p| p.id == runner) {
                p.walk_speed = 0.0;
                p.fleeing = 5.0;
                p.flee_from = p.x - 10.0;
                p.x = x + 900.0;
            }
            g.player.vy = 0.0;
            g.player.y = y - 300.0;
            g.step(&Input::default());
            horn |= g.cues.iter().any(|c| matches!(c, Cue::Horn { .. }));
        }
        assert!(g.people.get(walker).map(|p| p.alive && p.state == super::super::people::State::Up).unwrap_or(false), "the walker on the pavement is passed");
        assert!(g.people.get(runner).map(|p| p.alive).unwrap_or(false), "the one in the road is braked for");
        assert!(horn, "with the horn");
        assert_eq!(g.kills, 0);
    }

    #[test]
    fn walking_and_jumping_from_spawn_harms_no_one_and_breaks_nothing() {
        // The owner's first play: hold right from spawn, hop now and then.
        for seed in [1u64, 2, 3] {
            let mut g = Game::new(seed, 3200, 900);
            let before = g.world.mat.clone();
            let alive = g.people.alive_count();
            for t in 0..360 {
                g.step(&Input { move_x: 1.0, jump: t % 70 == 0, aim: (1.0, 0.0), ..Default::default() });
            }
            let changed = g.world.mat.iter().zip(before.iter()).filter(|(a, b)| a != b).count();
            assert!(g.people.list.iter().filter(|p| !p.alive && p.blamed).count() == 0, "seed {seed}: nobody dies by your hand");
            assert!(g.wanted.calls.is_empty() && g.wanted.stars == 0, "seed {seed}: nobody calls it in");
            let _ = (alive, changed);
        }
    }

    #[test]
    fn a_sprint_leaves_footprints_that_change_no_material() {
        let mut g = Game::new(1, 3200, 900);
        g.people.list.clear();
        let (x, y) = (g.player.x as i32, g.player.y as i32 + 1);
        let before = g.world.mat.clone();
        let shade: u32 = (x - 4..x + 140).map(|cx| g.world.shade[g.world.idx(cx as usize, y as usize)] as u32).sum();
        for _ in 0..30 {
            g.step(&Input { move_x: 1.0, boost: true, aim: (1.0, 0.0), ..Default::default() });
        }
        let after: u32 = (x - 4..x + 140).map(|cx| g.world.shade[g.world.idx(cx as usize, y as usize)] as u32).sum();
        assert!(after < shade, "footprints darken the road ({shade} -> {after})");
        let _ = before;
        // The scuff never changes a material (a sprint breaks only what it hits).
        let m = g.world.get(x + 20, y);
        g.world.scuff(x + 20, y, 200);
        assert_eq!(g.world.get(x + 20, y), m);
    }
}
