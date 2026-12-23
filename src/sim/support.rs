//! What the ship will send you: hold the call key and enter the signal. A finished signal arms a
//! marker; throw it, and a moment later the thing arrives where it landed. It doesn't care who's
//! there, you included.

use super::game::{Fx, Game, Proj, ProjK};
use super::heat;
use super::mat::*;
use super::people::{Act, How, Weapon};
use super::player::{Input, PState};
use super::profile::Profile;
use super::vehicles::VState;
use super::world::{PCell, Particle, Piece, PK};
use super::Cue;
use macroquad::math::{vec2, Vec2};

/// Something the ship can send. `GameCfg::support` lists what you brought (up to four).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Call {
    /// A burning beam walked along the street.
    Lash,
    /// A pod of meat, dropped hard on whoever's under it.
    Pod,
    /// Spores: everyone who breathes them turns on everyone else.
    Spores,
    /// A tendril from the sky takes what you point at.
    Tendril,
    /// A growth that lashes at anything near it.
    Polyp,
    /// The sky goes out for a while.
    Eclipse,
}

/// One stroke of a signal.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stroke {
    Up,
    Down,
    Left,
    Right,
}
use Stroke::*;

impl Call {
    pub const ALL: [Call; 6] = [Call::Lash, Call::Pod, Call::Spores, Call::Tendril, Call::Polyp, Call::Eclipse];

    pub fn id(self) -> &'static str {
        match self {
            Call::Lash => "lash",
            Call::Pod => "pod",
            Call::Spores => "spores",
            Call::Tendril => "tendril",
            Call::Polyp => "polyp",
            Call::Eclipse => "eclipse",
        }
    }

    pub fn from_id(s: &str) -> Option<Call> {
        Call::ALL.into_iter().find(|c| c.id() == s)
    }

    pub fn name(self) -> &'static str {
        match self {
            Call::Lash => "THE LASH",
            Call::Pod => "MEAT POD",
            Call::Spores => "SPORES",
            Call::Tendril => "TENDRIL",
            Call::Polyp => "POLYP",
            Call::Eclipse => "ECLIPSE",
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            Call::Lash => "A burning beam, walked down the street the way you threw. Don't be in front of it.",
            Call::Pod => "Half a ton of meat from a great height. Lands on them, feeds and heals you.",
            Call::Spores => "A cloud. Whoever breathes it sees an enemy in everyone. It isn't good for you either.",
            Call::Tendril => "Mark a person, a car or a roof. The ship reaches down, slams it, and keeps the soft ones.",
            Call::Polyp => "It takes root and whips whatever comes near for a while. It has never met you.",
            Call::Eclipse => "The ship crosses the sky. Dark for twenty seconds: they lose you, and their nerve.",
        }
    }

    /// The strokes that ask for it. The stronger the call, the longer the signal; none is the
    /// start of another.
    pub fn signal(self) -> &'static [Stroke] {
        match self {
            Call::Pod => &[Down, Down, Up, Right],
            Call::Tendril => &[Up, Down, Down, Left],
            Call::Spores => &[Right, Down, Right, Up, Left],
            Call::Polyp => &[Down, Up, Left, Up, Right],
            Call::Lash => &[Right, Left, Right, Down, Down, Up],
            Call::Eclipse => &[Up, Up, Down, Left, Right, Down, Up],
        }
    }

    /// Seconds before the ship will do it again.
    pub fn cooldown(self) -> f32 {
        match self {
            Call::Pod => 45.0,
            Call::Tendril => 22.0,
            Call::Spores => 40.0,
            Call::Polyp => 45.0,
            Call::Lash => 55.0,
            Call::Eclipse => 80.0,
        }
    }

    /// How many the ship can spare a night.
    pub fn uses(self) -> u8 {
        match self {
            Call::Tendril => 6,
            Call::Eclipse => 2,
            Call::Lash => 3,
            _ => 4,
        }
    }

    /// The beat between the marker landing and the thing arriving.
    pub fn delay(self) -> f32 {
        match self {
            Call::Lash => 1.1,
            Call::Pod => 1.0,
            Call::Spores => 0.7,
            Call::Tendril => 0.6,
            Call::Polyp => 0.8,
            Call::Eclipse => 0.0,
        }
    }
}

/// What a profile takes down with it: what it chose on the ship, or else the lash, the pod and
/// whatever's been unlocked. Up to four.
pub fn loadout(p: &Profile) -> Vec<Call> {
    let mut v: Vec<Call> = Vec::new();
    let base = ["lash".to_string(), "pod".to_string()];
    let from: Vec<&String> = if p.loadout.is_empty() { base.iter().chain(p.calls.iter()).collect() } else { p.loadout.iter().collect() };
    for id in from {
        if let Some(c) = Call::from_id(id).filter(|c| !v.contains(c)) {
            v.push(c);
        }
    }
    v.truncate(4);
    v
}

/// First-time tip bits (kept high, clear of `game::tip`).
pub const TIP_CALL: u32 = 24;
pub const TIP_MARKER: u32 = 25;

/// A call you brought: what's left of it.
#[derive(Clone, Copy, Debug)]
pub struct Slot {
    pub call: Call,
    pub uses: u8,
    pub cool: f32,
}

/// The thing you throw: it sticks where it lands, and hums.
#[derive(Clone, Copy, Debug)]
pub struct Marker {
    pub call: Call,
    pub pos: Vec2,
    pub vel: Vec2,
    pub landed: bool,
    /// Seconds in the air, then seconds since it landed.
    pub t: f32,
    /// Which way it was thrown.
    pub dir: f32,
}

#[derive(Clone, Debug)]
pub struct Lash {
    pub x0: f32,
    pub y0: f32,
    pub dir: f32,
    pub t: f32,
    /// Where the beam meets the street, and where it leaves the ship.
    pub tip: Vec2,
    pub from: Vec2,
    hit: Vec<u32>,
    hit_you: bool,
}
pub const LASH_T: f32 = 2.4;
pub const LASH_SPAN: f32 = 380.0;

#[derive(Clone, Copy, Debug)]
pub struct Pod {
    pub pos: Vec2,
    pub to: f32,
    pub vy: f32,
    pub landed: bool,
    /// Since it landed.
    pub t: f32,
    pub meat: f32,
    /// Feeding you now.
    pub feeding: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Cloud {
    pub at: Vec2,
    pub r: f32,
    pub t: f32,
}
pub const CLOUD_T: f32 = 11.0;

/// Somebody who breathed it in.
#[derive(Clone, Copy, Debug)]
pub struct Rabid {
    pub id: u32,
    pub t: f32,
    cool: f32,
}

impl Rabid {
    pub fn new(id: u32, t: f32) -> Rabid {
        Rabid { id, t, cool: 0.0 }
    }
}

/// What a tendril has hold of.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Grip {
    Person(u32),
    Car(usize),
    Supe(usize),
    You,
    Roof,
    /// Nothing: it stabs the street.
    Street,
}

#[derive(Clone, Debug)]
pub struct Tendril {
    pub at: Vec2,
    pub tip: Vec2,
    pub grip: Grip,
    pub t: f32,
    pub dir: f32,
    pub slammed: bool,
    /// The bit of building it tore off.
    pub chunk: Vec<PCell>,
}
pub const TEND_GRAB: f32 = 0.35;
pub const TEND_LIFT: f32 = 0.65;
pub const TEND_SLAM: f32 = 1.2;
pub const TEND_HIT: f32 = 1.32;
pub const TEND_END: f32 = 2.4;

#[derive(Clone, Copy, Debug)]
pub struct Polyp {
    pub at: Vec2,
    pub t: f32,
    pub hp: f32,
    /// Its three whips: where each last struck, and how long ago.
    pub whips: [(Vec2, f32); 3],
    next: usize,
    cool: f32,
    pub hit: f32,
}
pub const POLYP_HP: f32 = 240.0;
pub const POLYP_T: f32 = 25.0;
pub const POLYP_REACH: f32 = 80.0;
pub const ECLIPSE_T: f32 = 20.0;

/// State for one descent (`Game::support`).
#[derive(Clone, Default)]
pub struct Support {
    pub slots: Vec<Slot>,
    /// The call key is down: the panel's open.
    pub open: bool,
    pub typed: Vec<Stroke>,
    /// It didn't catch that (seconds left of saying so), and why.
    pub cough: f32,
    pub why: &'static str,
    /// A marker in your hand.
    pub armed: Option<Call>,
    pub markers: Vec<Marker>,
    pub lashes: Vec<Lash>,
    pub pods: Vec<Pod>,
    pub clouds: Vec<Cloud>,
    pub rabid: Vec<Rabid>,
    pub tendrils: Vec<Tendril>,
    pub polyps: Vec<Polyp>,
    /// Seconds of eclipse left.
    pub eclipse: f32,
    dark_was: f32,
    prev: [bool; 4],
    /// The button that threw a marker is still down: it doesn't punch as well.
    spent: bool,
    told: u8,
    /// What the call key's called, for the hints (the app fills it in).
    pub key: &'static str,
}

const SKY: f32 = -70.0;

impl Game {
    pub(crate) fn begin_support(&mut self, calls: Vec<Call>) {
        for c in calls {
            if self.support.slots.len() < 4 && !self.support.slots.iter().any(|s| s.call == c) {
                self.support.slots.push(Slot { call: c, uses: c.uses(), cool: 0.0 });
            }
        }
    }

    /// While the call key is held: the input you get instead (the move keys went into the signal).
    pub(crate) fn support_input(&mut self, inp: &Input) -> Option<Input> {
        let now = [inp.up, inp.down, inp.left, inp.right];
        let was = std::mem::replace(&mut self.support.prev, now);
        let able = !self.support.slots.is_empty() && self.player.alive() && self.qte.is_none() && self.extract.is_none() && self.duel.is_none();
        if !able {
            self.support.open = false;
            self.support.typed.clear();
            return None;
        }
        if !inp.punch_h && !inp.punch_p {
            self.support.spent = false;
        }
        self.support.open = inp.call_h;
        if !inp.call_h {
            self.support.typed.clear();
        }
        // A marker in the hand: the left button throws it, the right puts it away.
        let mut out = None;
        if let Some(call) = self.support.armed {
            if inp.punch_p {
                self.throw_marker(call, inp.aim);
                self.support.armed = None;
                self.support.spent = true;
            } else if inp.grab_p {
                self.support.armed = None;
                self.cues.push(Cue::Whoosh(self.player.chest()));
            }
            out = Some(Input { punch_p: false, punch_h: false, grab_p: false, ..*inp });
        } else if self.support.spent {
            out = Some(Input { punch_p: false, punch_h: false, ..*inp });
        }
        if !inp.call_h {
            return out;
        }
        for (k, s) in [Up, Down, Left, Right].into_iter().enumerate() {
            if now[k] && !was[k] {
                self.stroke(s);
            }
        }
        Some(Input { aim: inp.aim, call_h: true, sense_h: inp.sense_h, ..Default::default() })
    }

    /// One stroke of a signal.
    fn stroke(&mut self, s: Stroke) {
        if self.jammed() {
            self.cough("JAMMED");
            return;
        }
        self.support.typed.push(s);
        let typed = self.support.typed.clone();
        let Some(k) = self.support.slots.iter().position(|c| c.call.signal().starts_with(&typed)) else {
            self.cough("IT DIDN'T CATCH THAT");
            return;
        };
        self.cues.push(Cue::Stroke(typed.len() as u8));
        let slot = self.support.slots[k];
        if slot.call.signal().len() > typed.len() {
            return;
        }
        // The whole of it.
        if slot.uses == 0 {
            self.cough("NONE LEFT");
            return;
        }
        if slot.cool > 0.0 {
            self.cough("NOT YET");
            return;
        }
        self.support.typed.clear();
        self.cues.push(Cue::QteGood);
        if slot.call == Call::Eclipse {
            self.spend(slot.call);
            self.begin_eclipse();
        } else {
            self.support.armed = Some(slot.call);
            self.tip(TIP_MARKER, "Left click throws the marker. It comes down where that lands. So stand somewhere else.");
        }
    }

    fn cough(&mut self, why: &'static str) {
        self.support.typed.clear();
        self.support.cough = 0.7;
        self.support.why = why;
        self.cues.push(Cue::Cough);
    }

    fn spend(&mut self, call: Call) {
        let free = self.sandbox.is_some();
        if let Some(s) = self.support.slots.iter_mut().find(|s| s.call == call) {
            s.cool = call.cooldown();
            if free {
                // The sandbox never runs out.
                s.cool = 4.0;
            } else {
                s.uses = s.uses.saturating_sub(1);
            }
        }
    }

    fn throw_marker(&mut self, call: Call, aim: Vec2) {
        self.spend(call);
        let from = self.player.chest() + vec2(self.player.facing * 6.0, -8.0);
        let d = aim - from;
        let d = d.normalize_or(vec2(self.player.facing, 0.0)) * d.length().min(460.0);
        let time = (d.length() / 560.0).clamp(0.26, 0.8);
        let g = 900.0 * self.world.grav_at(from.y);
        let vel = d / time - vec2(0.0, 0.5 * g * time);
        let dir = if d.x.abs() > 2.0 { d.x.signum() } else { self.player.facing };
        self.support.markers.push(Marker { call, pos: from, vel, landed: false, t: 0.0, dir });
        self.cues.push(Cue::Whoosh(from));
    }

    /// Hurt someone for a call: yours, and by power.
    fn ship_harm(&mut self, i: usize, at: Vec2, imp: Vec2, dmg: f32) {
        self.people.method = How::Power;
        let mut cues = std::mem::take(&mut self.cues);
        self.people.hurt(i, at, imp, dmg, &mut self.world, &mut cues, true);
        self.cues = cues;
    }

    /// Whatever roofs this place (a street overhead, a station's hull) gets a hole in it. The
    /// buildings stand behind the street, so they don't count.
    fn open_the_roof(&mut self, at: Vec2) -> bool {
        let b = self.world.building_at(at.x).map(|b| (self.world.buildings[b].top - 20, self.world.buildings[b].ground));
        let mut any = false;
        let mut y = 0;
        while (y as f32) < at.y - 26.0 {
            let m = self.world.get(at.x as i32, y);
            let shop = b.map(|(top, ground)| y >= top && ground as f32 >= at.y - 20.0).unwrap_or(false);
            if kind(m) == Kind::Solid && !shop && !matches!(m, FOLIAGE | LAMP) {
                self.world.blast(at.x, y as f32, 9.0, 900.0, vec2(0.0, 260.0));
                any = true;
                y += 6;
            }
            y += 3;
        }
        if any {
            self.thud(at - vec2(0.0, 30.0), 0.7);
        }
        any
    }

    /// Yours, and they know it.
    fn ship_seen(&mut self, at: Vec2, call: Call) {
        self.violence_t = 3.0;
        self.people.alarm(&self.world, at, 380.0, 1.6);
        if !self.player.disguised {
            let c = self.player.chest();
            self.heat.add(10.0, c);
        } else if self.heat.stars == 0 {
            // Something's up, and nobody's saying it was you.
            self.heat.add(heat::STARS[0], at);
        }
        let bit = 1u8 << Call::ALL.iter().position(|c| *c == call).unwrap_or(0);
        if self.support.told & bit == 0 {
            self.support.told |= bit;
            self.news.push(
                match call {
                    Call::Lash => "'SUNBEAM' DESTROYS STREET: COUNCIL BLAMES CLIMATE",
                    Call::Pod => "MEAT FALLS FROM SKY: FOOD STANDARDS 'WOULD NOT RECOMMEND'",
                    Call::Spores => "RESIDENTS ASKED NOT TO BREATHE, OR BITE",
                    Call::Tendril => "WEATHER WARNING: GUSTS, SHOWERS, 'AN ARM'",
                    Call::Polyp => "INVASIVE SPECIES FOUND IN TOWN CENTRE. 'IT FOUND US', SAY SURVIVORS",
                    Call::Eclipse => "UNSCHEDULED ECLIPSE: ASTRONOMERS 'AS SURPRISED AS ANYONE'",
                }
                .into(),
            );
        }
    }

    /// Once a tick, after the vehicles and before the world. `dt` is world time (slowed by QTEs).
    pub(crate) fn step_support(&mut self, _inp: &Input, dt: f32) {
        self.support.cough = (self.support.cough - crate::DT).max(0.0);
        for s in self.support.slots.iter_mut() {
            s.cool = (s.cool - dt).max(0.0);
        }
        if !self.support.slots.is_empty() && !self.jammed() && self.tick % 30 == 0 && (self.heat.stars >= 2 || self.stats.time > 40.0) && self.lines.is_empty() {
            let key = if self.support.key.is_empty() { "X" } else { self.support.key };
            self.tip(TIP_CALL, &format!("I can help from up here. Hold {} and spell it out with the move keys. I'm a good listener.", key));
        }
        if !self.support.markers.is_empty() {
            self.step_markers(dt);
        }
        if !self.support.lashes.is_empty() {
            self.step_lashes(dt);
        }
        if !self.support.pods.is_empty() {
            self.step_pods(dt);
        }
        if !self.support.clouds.is_empty() {
            self.step_clouds(dt);
        }
        if !self.support.rabid.is_empty() {
            self.step_rabid(dt);
        }
        if !self.support.tendrils.is_empty() {
            self.step_tendrils(dt);
        }
        if !self.support.polyps.is_empty() {
            self.step_polyps(dt);
        }
        if self.support.eclipse > 0.0 {
            self.step_eclipse(dt);
        }
    }

    // ------------------------------------------------------------- the marker

    fn step_markers(&mut self, dt: f32) {
        let mut ms = std::mem::take(&mut self.support.markers);
        let mut due = Vec::new();
        for m in ms.iter_mut() {
            let was = m.t;
            m.t += dt;
            if !m.landed {
                m.vel.y += 900.0 * self.world.grav_at(m.pos.y) * dt;
                m.vel.x += self.wind() * 260.0 * dt;
                let n = (m.vel.length() * dt / 2.0).ceil().max(1.0) as i32;
                let st = m.vel * dt / n as f32;
                for _ in 0..n {
                    let q = m.pos + st;
                    let wall = self.world.walk_blocked(q.x as i32, q.y as i32) || q.y >= self.world.h as f32 - 6.0;
                    let caught = m.call == Call::Tendril
                        && m.t > 0.06
                        && (self.people.list.iter().any(|p| p.alive && !p.gone && !p.held && (p.body.center() - q).length() < 9.0)
                            || self.vehicles.list.iter().any(|v| !v.gone && v.state != VState::Held && v.contains(q, 0.0))
                            || self.rivals.iter().any(|r| r.fighting() && (r.chest() - q).length() < 12.0));
                    if wall || caught {
                        m.landed = true;
                        break;
                    }
                    m.pos = q;
                }
                if m.t > 4.0 {
                    m.landed = true;
                }
                if m.landed {
                    m.t = 0.0;
                    self.cues.push(Cue::Hum(m.pos));
                    // The ship answers.
                    self.cues.push(Cue::Groan(m.pos));
                    self.people.alarm(&self.world, m.pos, 60.0, 0.5);
                }
                continue;
            }
            if (m.t * 3.0) as i32 != (was * 3.0) as i32 {
                self.cues.push(Cue::Hum(m.pos));
            }
            if m.call == Call::Pod && was < 0.35 && m.t >= 0.35 {
                self.cues.push(Cue::Jet(m.pos));
            }
            if m.t >= m.call.delay() {
                due.push(*m);
            }
        }
        ms.retain(|m| !(m.landed && m.t >= m.call.delay()));
        self.support.markers = ms;
        for m in due {
            self.arrive(m.call, m.pos, m.dir);
        }
    }

    /// The thing itself, at a place (also for tests, toys and shots).
    pub fn arrive(&mut self, call: Call, at: Vec2, dir: f32) {
        let at = vec2(at.x.clamp(12.0, self.world.w as f32 - 12.0), at.y);
        match call {
            Call::Lash => {
                self.open_the_roof(at);
                self.support.lashes.push(Lash { x0: at.x, y0: at.y, dir, t: 0.0, tip: at, from: vec2(at.x + dir * 90.0, SKY), hit: Vec::new(), hit_you: false });
                self.kick(vec2(0.0, 1.0), 12.0);
                self.shake(0.5);
                self.cues.push(Cue::Boom(at));
                self.flash = self.flash.max(if self.flashes { 0.25 } else { 0.0 });
            }
            Call::Pod => {
                self.support.pods.push(Pod { pos: vec2(at.x, SKY), to: at.y, vy: 760.0, landed: false, t: 0.0, meat: 100.0, feeding: false });
            }
            Call::Spores => {
                self.support.clouds.push(Cloud { at: at - vec2(0.0, 14.0), r: 12.0, t: 0.0 });
                self.cues.push(Cue::Splat(at));
                self.cues.push(Cue::GasLeak(at));
                self.world.gibs(at - vec2(0.0, 6.0), vec2(0.0, -160.0), 14, 0xb8a040);
                self.thud(at, 0.3);
            }
            Call::Tendril => {
                self.open_the_roof(at);
                let grip = self.what_is_at(at);
                self.support.tendrils.push(Tendril { at, tip: vec2(at.x - dir * 60.0, SKY), grip, t: 0.0, dir, slammed: false, chunk: Vec::new() });
                self.cues.push(Cue::Whoosh(at));
            }
            Call::Polyp => {
                self.open_the_roof(at);
                self.support.polyps.push(Polyp { at, t: 0.0, hp: POLYP_HP, whips: [(at, 9.0); 3], next: 0, cool: 0.9, hit: 0.0 });
                self.world.gibs(at - vec2(0.0, 4.0), vec2(0.0, -120.0), 12, 0x7a3048);
                self.world.splat(at, 9.0, 150);
                self.cues.push(Cue::Splat(at));
                self.thud(at, 0.5);
            }
            Call::Eclipse => {
                self.begin_eclipse();
                return;
            }
        }
        self.ship_seen(at, call);
    }

    /// Everyone near a heavy landing: under it, or thrown by it.
    fn shockwave(&mut self, at: Vec2, inner: f32, outer: f32, kill: f32, dmg: f32, imp: f32, skip: Option<u32>) {
        for i in 0..self.people.list.len() {
            let p = &self.people.list[i];
            if p.gone || p.held || Some(p.id) == skip {
                continue;
            }
            let c = p.body.center();
            let d = (c - at).length();
            if d > outer {
                continue;
            }
            let k = 1.0 - d / outer;
            let dir = (c - at).normalize_or(vec2(0.0, -1.0));
            if d < inner {
                self.ship_harm(i, c, vec2(dir.x * 300.0, 900.0), kill);
            } else {
                self.ship_harm(i, c, dir * imp * k + vec2(0.0, -imp * 0.5 * k), dmg * k + 6.0);
            }
        }
        for v in self.vehicles.list.iter_mut() {
            let d = (v.center() - at).length();
            if d < outer && v.state != VState::Held && !v.gone {
                let k = 1.0 - d / outer;
                v.hurt(if d < inner + 16.0 { 320.0 } else { 90.0 * k }, vec2((v.center().x - at.x).signum() * imp * 0.6 * k, -imp * 0.5 * k), true);
            }
        }
        for r in self.rivals.iter_mut() {
            let d = (r.chest() - at).length();
            if d < outer && r.fighting() {
                let k = 1.0 - d / outer;
                r.hurt(if d < inner { 110.0 } else { 40.0 * k }, vec2((r.chest().x - at.x).signum(), -0.6) * imp * k);
            }
        }
        self.strike_big(at, outer * 0.6, dmg, vec2(0.0, 1.0), imp, true);
        self.people.shake_morale(at, 300.0, 0.35, &self.world);
    }

    // ------------------------------------------------------------- the lash

    fn step_lashes(&mut self, dt: f32) {
        let mut ls = std::mem::take(&mut self.support.lashes);
        for l in ls.iter_mut() {
            l.t += dt;
            let k = (l.t / LASH_T).min(1.0);
            // Slow off the mark, then it runs.
            let e = k * k * (3.0 - 2.0 * k);
            let x = (l.x0 + l.dir * (e * LASH_SPAN - 20.0)).clamp(8.0, self.world.w as f32 - 8.0);
            let y = self.world.surface_below(x as i32, l.y0 as i32 - 34, 80).map(|y| y as f32).unwrap_or(l.y0);
            l.tip = vec2(x, y);
            l.from = vec2(l.x0 + l.dir * (90.0 + e * LASH_SPAN * 0.35), SKY);
            let tip = l.tip;
            let n = self.tick;
            if n % 2 == 0 && tip.y < l.y0 + 7.0 {
                self.world.blast(tip.x, tip.y, 6.0, 170.0, vec2(l.dir * 200.0, -120.0));
                self.world.ignite(tip.x as i32, tip.y as i32 - 3, 4);
                self.world.scorch(tip, 12.0);
            }
            if n % 9 == 0 {
                self.open_the_roof(tip);
                // The front of whatever's behind it, opened in a line.
                let up = self.rng.range(14.0, 150.0);
                if self.world.building_at(tip.x).is_some() {
                    self.world.blast(tip.x + l.dir * 3.0, tip.y - up, 9.0, 220.0, vec2(l.dir * 160.0, 60.0));
                    self.world.ignite(tip.x as i32, (tip.y - up) as i32, 6);
                }
                self.people.alarm(&self.world, tip, 400.0, 1.0);
                self.people.shake_morale(tip, 320.0, 0.12, &self.world);
                self.strike_big(tip - vec2(0.0, 14.0), 20.0, 40.0, vec2(l.dir, 0.0), 300.0, true);
            }
            if n % 6 == 0 {
                self.cues.push(Cue::Laser(tip));
            }
            if n % 20 == 0 {
                self.cues.push(Cue::Fire(tip));
            }
            for i in 0..self.people.list.len() {
                let p = &self.people.list[i];
                if p.gone || p.held {
                    continue;
                }
                let c = p.body.center();
                let dx = (c.x - tip.x).abs();
                if dx > 30.0 || c.y > tip.y + 8.0 || c.y < tip.y - 90.0 || l.hit.contains(&p.id) {
                    continue;
                }
                if dx < 10.0 {
                    l.hit.push(p.id);
                    self.ship_harm(i, c, vec2(l.dir * 420.0, -320.0), 175.0);
                    self.people.list[i].char_k = 1.0;
                    self.people.list[i].burning = 4.0;
                } else if self.people.list[i].burning <= 0.0 {
                    self.people.list[i].burning = 3.0;
                    self.people.list[i].by_player = true;
                }
            }
            for v in self.vehicles.list.iter_mut() {
                if !v.gone && !v.exploded && v.state != VState::Held && (v.pos.x - tip.x).abs() < v.w * 0.5 && v.center().y < tip.y + 4.0 {
                    v.hurt(dt * 1100.0, vec2(l.dir * 12.0, -14.0), true);
                }
            }
            for r in self.rivals.iter_mut() {
                if r.fighting() && r.dormant.is_none() && (r.chest().x - tip.x).abs() < 13.0 && r.chest().y < tip.y + 4.0 {
                    r.hurt(dt * 330.0, vec2(l.dir * 60.0, -20.0));
                }
            }
            let c = self.player.chest();
            if !l.hit_you && (c.x - tip.x).abs() < 11.0 && c.y < tip.y + 4.0 && self.player.hurt(44.0, vec2(l.dir * 520.0, -260.0)) {
                l.hit_you = true;
                self.shake(0.6);
                self.bonus_text(c - vec2(0.0, 26.0), "IT DOESN'T CARE", 0xff5040);
            }
            for _ in 0..2 {
                let v = vec2(self.rng.sym() * 220.0, -self.rng.range(60.0, 320.0));
                self.world.parts_push(Particle { x: tip.x, y: tip.y - 3.0, vx: v.x, vy: v.y, col: if self.rng.chance(0.5) { 0xffb060 } else { 0x70ffe0 }, kind: PK::Ember, mat: AIR, life: 0.5 + self.rng.f() * 0.5, size: 1 });
            }
            self.shake(0.04);
        }
        ls.retain(|l| l.t < LASH_T);
        self.support.lashes = ls;
    }

    // ------------------------------------------------------------- the pod

    fn step_pods(&mut self, dt: f32) {
        let mut ps = std::mem::take(&mut self.support.pods);
        for p in ps.iter_mut() {
            if !p.landed {
                p.vy = (p.vy + 900.0 * dt).min(1300.0);
                let n = (p.vy * dt / 4.0).ceil().max(1.0) as i32;
                for _ in 0..n {
                    p.pos.y += p.vy * dt / n as f32;
                    if p.pos.y >= p.to - 1.0 {
                        p.landed = true;
                        break;
                    }
                    // Straight through anything in the way.
                    if kind(self.world.get(p.pos.x as i32, p.pos.y as i32)) == Kind::Solid {
                        self.world.blast(p.pos.x, p.pos.y, 12.0, 420.0, vec2(0.0, 300.0));
                        self.cues.push(Cue::Smash(p.pos, 0.8));
                        self.shake(0.12);
                    }
                }
                if p.landed {
                    p.pos.y = p.to;
                    let at = p.pos;
                    self.world.blast(at.x, at.y - 2.0, 9.0, 190.0, vec2(0.0, 200.0));
                    self.shockwave(at - vec2(0.0, 10.0), 17.0, 64.0, 420.0, 34.0, 900.0, None);
                    self.world.gibs(at - vec2(0.0, 8.0), vec2(0.0, -300.0), 30, 0xa84048);
                    self.world.spray_blood(at - vec2(0.0, 6.0), vec2(0.0, -1.0), 40, 300.0);
                    self.world.splat(at, 16.0, 180);
                    self.thud(at, 0.95);
                    self.kick(vec2(0.0, 1.0), 14.0);
                    self.stop(0.07);
                    self.cues.push(Cue::Slam(at));
                    self.cues.push(Cue::Splat(at));
                    let d = (self.player.chest() - at).length();
                    let away = vec2((self.player.chest().x - at.x).signum(), -0.7);
                    if (self.player.m.pos.x - at.x).abs() < 17.0 && d < 44.0 {
                        if self.player.hurt(46.0, away * 700.0) {
                            self.bonus_text(at - vec2(0.0, 44.0), "MIND YOUR HEAD", 0xff5040);
                        }
                    } else if d < 56.0 {
                        self.player.hurt(12.0, away * 460.0);
                    }
                }
                continue;
            }
            let was = p.t;
            p.t += dt;
            // It sits on whatever's left under it.
            if !self.world.walk_blocked(p.pos.x as i32, p.pos.y as i32) {
                if let Some(y) = self.world.surface_below(p.pos.x as i32, p.pos.y as i32, 4) {
                    p.pos.y = y as f32;
                } else {
                    p.pos.y += 260.0 * dt * self.world.grav_at(p.pos.y);
                }
            }
            if was < 0.7 && p.t >= 0.7 {
                self.cues.push(Cue::Sever(p.pos));
                self.cues.push(Cue::Splat(p.pos));
                self.world.gibs(p.pos - vec2(0.0, 18.0), vec2(0.0, -200.0), 12, 0xc05058);
            }
            p.feeding = false;
            let c = self.player.chest();
            let me = &mut self.player;
            if p.t > 0.8 && p.meat > 0.0 && me.alive() && (c - (p.pos - vec2(0.0, 12.0))).length() < 44.0 && (me.hp < me.max_hp || me.biomass < 100.0) {
                p.feeding = true;
                let k = (dt * 62.0).min(p.meat);
                p.meat -= k;
                me.feed(k * 0.7);
                me.hp = (me.hp + me.max_hp * 0.0055 * k).min(me.max_hp);
                me.bloody = (me.bloody + dt * 0.5).min(1.0);
                if self.tick % 9 == 0 {
                    self.cues.push(Cue::Sever(p.pos));
                }
                if self.tick % 2 == 0 {
                    let from = p.pos - vec2(self.rng.sym() * 7.0, 14.0);
                    let v = (c - from) * 5.0 + vec2(self.rng.sym() * 30.0, -90.0);
                    self.world.parts_push(Particle { x: from.x, y: from.y, vx: v.x, vy: v.y, col: 0xb03040, kind: PK::Gib, mat: AIR, life: 0.2, size: 2 });
                }
                if p.meat <= 0.0 {
                    self.bonus_text(p.pos - vec2(0.0, 34.0), "LICKED CLEAN", 0x60e0d0);
                }
            }
        }
        ps.retain(|p| p.t < if p.meat <= 0.0 { 14.0 } else { 34.0 } && p.pos.y < self.world.h as f32 + 40.0);
        self.support.pods = ps;
    }

    // ------------------------------------------------------------- spores

    fn step_clouds(&mut self, dt: f32) {
        let mut cs = std::mem::take(&mut self.support.clouds);
        for c in cs.iter_mut() {
            c.t += dt;
            c.r += (92.0 - c.r) * (dt * 1.6).min(1.0);
            c.at.x += self.wind() * 26.0 * dt;
            for i in 0..self.people.list.len() {
                let p = &self.people.list[i];
                if !p.standing() || p.held || !inside_cloud(c, p.head()) || self.support.rabid.iter().any(|r| r.id == p.id) {
                    continue;
                }
                if self.rng.chance(dt * 2.4) && self.support.rabid.len() < 40 {
                    let (id, at, f) = (p.id, p.chest(), p.female);
                    self.support.rabid.push(Rabid { id, t: 10.0, cool: 0.3 });
                    self.cues.push(Cue::Scream(at, f));
                    if self.support.rabid.len() == 1 {
                        self.bonus_text(at - vec2(0.0, 24.0), "TURNED", 0xd8c040);
                    }
                }
            }
            if self.player.alive() && self.player.iframes <= 0.0 && inside_cloud(c, self.player.head()) {
                self.player.hurt_raw(dt * 7.0);
                if self.tick % 50 == 0 {
                    self.cues.push(Cue::Pain(self.player.head(), false));
                }
            }
        }
        cs.retain(|c| c.t < CLOUD_T);
        self.support.clouds = cs;
    }

    /// The turned go for whoever's nearest: with the gun if they've one, with their hands if not.
    fn step_rabid(&mut self, dt: f32) {
        let mut rs = std::mem::take(&mut self.support.rabid);
        let you = self.player.chest();
        for r in rs.iter_mut() {
            r.t -= dt;
            r.cool -= dt;
            let Some(i) = self.people.list.iter().position(|p| p.id == r.id) else {
                r.t = 0.0;
                continue;
            };
            if !self.people.list[i].alive || self.people.list[i].gone {
                r.t = 0.0;
            }
            if r.t <= 0.0 || !self.people.list[i].standing() || self.people.list[i].held {
                continue;
            }
            let me = self.people.list[i].chest();
            let mut best: Option<(usize, f32)> = None;
            for (j, q) in self.people.list.iter().enumerate() {
                if j == i || !q.standing() || q.held || (q.y - self.people.list[i].y).abs() > 40.0 {
                    continue;
                }
                let d = (q.chest() - me).length();
                if d < 230.0 && best.map(|b| d < b.1).unwrap_or(true) {
                    best = Some((j, d));
                }
            }
            let at_you = self.player.alive() && (you - me).length() < best.map(|b| b.1).unwrap_or(230.0) && (you.y - me.y).abs() < 40.0;
            let target = if at_you { Some((you, (you - me).length())) } else { best.map(|(j, d)| (self.people.list[j].chest(), d)) };
            let Some((to, d)) = target else { continue };
            let f = if to.x >= me.x { 1.0 } else { -1.0 };
            let gun = self.people.list[i].weapon().filter(|g| matches!(g, Weapon::Pistol | Weapon::Rifle));
            let clear = self.world.line_of_sight(me - vec2(0.0, 5.0), to);
            let p = &mut self.people.list[i];
            p.facing = f;
            p.fear = p.fear.max(1.0);
            if let (Some(gun), true) = (gun, d > 16.0 && clear) {
                p.act = Act::Reload;
                p.t = 0.4;
                let args = super::body::PoseArgs { root: vec2(p.x, p.y), facing: f, phase: p.phase, pose: super::body::Pose::Aim, aim: (to - me).normalize_or(vec2(f, 0.0)), breathe: 0.0 };
                p.body.pose(&args, vec2(p.vx, 0.0), false);
                if r.cool <= 0.0 {
                    r.cool = if gun == Weapon::Rifle { 0.16 } else { 0.42 };
                    let from = me + vec2(f * 13.0, -4.0);
                    let dir = (to - from).normalize_or(vec2(f, 0.0)).rotate(Vec2::from_angle(self.rng.sym() * 0.05));
                    self.proj.push(if at_you {
                        Proj { pos: from, vel: dir * 1400.0, kind: ProjK::Bullet { dmg: 7.0 }, life: 1.2 }
                    } else {
                        Proj { pos: from, vel: dir * 1500.0, kind: ProjK::Shot { dmg: 20.0 }, life: 0.5 }
                    });
                    self.fx.push(Fx::Flash { at: from, r: 4.0, t: 0.05 });
                    self.cues.push(if gun == Weapon::Rifle { Cue::Rifle(from) } else { Cue::Pistol(from) });
                }
                continue;
            }
            // Bare hands: run at them (a civilian's flight, pointed the other way).
            p.t = 0.4;
            if p.role.is_force() {
                p.act = Act::Reload;
                p.vx = if d > 12.0 { f * 90.0 } else { 0.0 };
            } else {
                p.act = if d > 12.0 { Act::Flee } else { Act::Idle };
                p.danger = me - vec2(f * 60.0, 0.0);
            }
            if d < 17.0 && r.cool <= 0.0 {
                r.cool = 0.42;
                self.cues.push(Cue::Punch(to));
                if at_you {
                    self.player.hurt(6.0, vec2(f * 120.0, -40.0));
                } else if let Some((j, _)) = best {
                    let lift = if self.rng.chance(0.3) { 330.0 } else { 90.0 };
                    let up = self.rng.range(0.0, 10.0);
                    self.ship_harm(j, to - vec2(0.0, up), vec2(f * 130.0, -lift), 24.0);
                    self.cues.push(Cue::Bone(to));
                }
            }
        }
        for r in rs.iter().filter(|r| r.t <= 0.0) {
            if let Some(p) = self.people.list.iter_mut().find(|p| p.id == r.id && p.standing()) {
                p.act = if p.role.is_force() { Act::Pursue } else { Act::Idle };
                p.t = 1.0;
            }
        }
        rs.retain(|r| r.t > 0.0);
        self.support.rabid = rs;
    }

    // ------------------------------------------------------------- the tendril

    fn what_is_at(&self, at: Vec2) -> Grip {
        let near = |p: Vec2| (p - at).length();
        let supe = self.rivals.iter().enumerate().filter(|(_, r)| r.fighting() && r.dormant.is_none()).map(|(k, r)| (k, near(r.chest()))).filter(|r| r.1 < 30.0).min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((k, _)) = supe {
            return Grip::Supe(k);
        }
        let person = self.people.list.iter().filter(|p| !p.gone && !p.held && p.pin.is_none()).map(|p| (p.id, near(p.body.center()) + if p.alive { 0.0 } else { 12.0 })).filter(|p| p.1 < 30.0).min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((id, _)) = person.filter(|p| p.1 < 14.0) {
            return Grip::Person(id);
        }
        if let Some(v) = self.vehicles.list.iter().position(|v| !v.gone && v.state != VState::Held && (v.contains(at, 9.0) || near(v.center()) < 26.0)) {
            return Grip::Car(v);
        }
        if let Some((id, _)) = person {
            return Grip::Person(id);
        }
        if self.player.alive() && near(self.player.chest()) < 26.0 {
            return Grip::You;
        }
        if at.y < self.ground() - 40.0 && self.world.building_at(at.x).is_some() {
            return Grip::Roof;
        }
        Grip::Street
    }

    fn step_tendrils(&mut self, dt: f32) {
        let mut ts = std::mem::take(&mut self.support.tendrils);
        for td in ts.iter_mut() {
            let was = td.t;
            td.t += dt;
            let person = |g: &Game, id: u32| g.people.list.iter().position(|p| p.id == id && !p.gone);
            // Where it is: down, wrapped, up, slammed, gone.
            let high = 128.0f32.min(td.at.y - 24.0).max(20.0);
            if td.t < TEND_GRAB {
                // It follows what it's after.
                if let Grip::Person(id) = td.grip {
                    if let Some(i) = person(self, id) {
                        td.at = self.people.list[i].body.center();
                    }
                }
                let k = td.t / TEND_GRAB;
                td.tip = vec2(td.at.x - td.dir * 60.0 * (1.0 - k), SKY + (td.at.y - SKY) * k * k);
            } else if td.t < TEND_LIFT {
                td.tip = td.at + vec2((td.t * 60.0).sin() * 1.5, 0.0);
            } else if td.t < TEND_SLAM {
                let k = (td.t - TEND_LIFT) / (TEND_SLAM - TEND_LIFT);
                let e = 1.0 - (1.0 - k) * (1.0 - k);
                td.tip = td.at + vec2(td.dir * 18.0 * k, -high * e);
            } else if td.t < TEND_HIT {
                let k = (td.t - TEND_SLAM) / (TEND_HIT - TEND_SLAM);
                td.tip = td.at + vec2(td.dir * (18.0 + 22.0 * k), -high * (1.0 - k * k));
            } else {
                let k = ((td.t - TEND_HIT - 0.25) / (TEND_END - TEND_HIT - 0.25)).clamp(0.0, 1.0);
                td.tip = td.at + vec2(td.dir * 40.0 * (1.0 - k), (SKY - 40.0 - td.at.y) * k * k);
            }
            let tip = td.tip;
            // The grab.
            if was < TEND_GRAB && td.t >= TEND_GRAB {
                self.cues.push(Cue::Sever(td.at));
                self.shake(0.25);
                match td.grip {
                    Grip::Person(id) => {
                        if let Some(i) = person(self, id) {
                            let p = &mut self.people.list[i];
                            p.ragdoll = true;
                            p.down_t = 0.0;
                            p.by_player = true;
                            p.body.asleep = false;
                            if p.alive {
                                self.cues.push(Cue::Scream(p.chest(), p.female));
                            }
                            self.world.spray_blood(tip, vec2(0.0, 1.0), 10, 120.0);
                        } else {
                            td.grip = Grip::Street;
                        }
                    }
                    Grip::Roof => {
                        td.chunk = self.tear_roof(td.at);
                        if td.chunk.is_empty() {
                            td.grip = Grip::Street;
                        }
                        self.cues.push(Cue::Creak(td.at));
                    }
                    Grip::Car(_) => self.cues.push(Cue::Creak(td.at)),
                    Grip::You => {
                        self.player.drop_held();
                        self.player.flying = false;
                        self.bonus_text(tip - vec2(0.0, 30.0), "NOT ME", 0xff5040);
                    }
                    _ => {}
                }
                if td.grip == Grip::Street {
                    // Nothing in it: it goes straight into the road.
                    self.world.blast(td.at.x, td.at.y, 13.0, 260.0, vec2(0.0, 300.0));
                    self.shockwave(td.at - vec2(0.0, 6.0), 12.0, 46.0, 200.0, 26.0, 700.0, None);
                    self.thud(td.at, 0.7);
                    td.t = TEND_HIT;
                    td.slammed = true;
                }
            }
            // Holding it.
            let holding = td.t >= TEND_GRAB && !td.slammed;
            match td.grip {
                Grip::Person(id) if td.t >= TEND_GRAB => {
                    if let Some(i) = person(self, id) {
                        let p = &mut self.people.list[i];
                        p.pin = Some(tip);
                        // A skewer nobody threw: it keeps the pin without a post to hang on.
                        p.skewer = u32::MAX;
                        p.ragdoll = true;
                        p.body.asleep = false;
                        if td.t >= TEND_END - 0.06 {
                            // Kept.
                            if p.alive {
                                p.alive = false;
                                p.hp = 0.0;
                                p.how = How::Power;
                            }
                            p.gone = true;
                            self.stats.souls += 1;
                            self.player.feed(6.0);
                        }
                    }
                }
                Grip::Car(k) if holding => {
                    // The list may have been pruned under it.
                    let same = self.vehicles.list.get(k).map(|v| !v.gone && (v.center() - tip).length() < 90.0).unwrap_or(false);
                    let k = if same { Some(k) } else { self.vehicles.list.iter().position(|v| !v.gone && (v.center() - tip).length() < 40.0) };
                    if let Some(k) = k {
                        td.grip = Grip::Car(k);
                        let v = &mut self.vehicles.list[k];
                        v.state = VState::Held;
                        v.siren = false;
                        v.by_player = true;
                        v.vel = Vec2::ZERO;
                        v.pos = tip + vec2(0.0, v.h);
                        v.ang = (td.t * 9.0).sin() * 0.22;
                    } else {
                        td.grip = Grip::Street;
                    }
                }
                Grip::Supe(k) if holding => {
                    if let Some(r) = self.rivals.get_mut(k) {
                        r.m.pos = tip + vec2(0.0, r.m.h as f32 * 0.5);
                        r.m.vel = Vec2::ZERO;
                    }
                }
                Grip::You if holding => {
                    self.player.m.pos = tip + vec2(0.0, 16.0);
                    self.player.m.vel = Vec2::ZERO;
                    self.player.state = PState::Stun { t: 0.15 };
                }
                _ => {}
            }
            if td.t >= TEND_HIT && !td.slammed {
                td.slammed = true;
                self.slam_down(td, tip);
            }
        }
        for td in ts.iter().filter(|t| t.t >= TEND_END) {
            if let Grip::Person(id) = td.grip {
                if let Some(p) = self.people.list.iter_mut().find(|p| p.id == id) {
                    p.pin = None;
                    p.skewer = 0;
                }
            }
        }
        ts.retain(|t| t.t < TEND_END);
        self.support.tendrils = ts;
    }

    /// Down it comes, whatever it was.
    fn slam_down(&mut self, td: &mut Tendril, at: Vec2) {
        let mut skip = None;
        match td.grip {
            Grip::Person(id) => {
                skip = Some(id);
                if let Some(i) = self.people.list.iter().position(|p| p.id == id && !p.gone) {
                    self.ship_harm(i, at, vec2(0.0, 1500.0), 300.0);
                    self.world.splat(at, 15.0, 230);
                    self.world.gibs(at, vec2(0.0, -260.0), 20, self.people.list[i].skin);
                }
            }
            Grip::Car(k) => {
                if let Some(v) = self.vehicles.list.get_mut(k) {
                    v.state = VState::Loose;
                    v.vel = vec2(td.dir * 80.0, 300.0);
                    v.hurt(2000.0, vec2(0.0, 100.0), true);
                }
            }
            Grip::Supe(k) => {
                if let Some(r) = self.rivals.get_mut(k) {
                    r.hurt(150.0, vec2(td.dir * 200.0, 600.0));
                }
            }
            Grip::You => {
                self.player.state = PState::Free;
                self.player.hurt(45.0, vec2(td.dir * 300.0, -420.0));
            }
            Grip::Roof => {
                // Thrown down into the street; the piece does the rest.
                let cells = std::mem::take(&mut td.chunk);
                let samples = (0..cells.len() as u32).filter(|k| k % 3 == 0).take(700).collect();
                let mass = cells.len() as f32;
                self.world.pieces.push(Piece { cells, x: at.x, y: at.y - 40.0, vx: td.dir * 260.0, vy: 620.0, ang: 0.0, av: td.dir * 2.2, samples, mass, age: 0.0, radius: 30.0 });
                self.cues.push(Cue::Whoosh(at));
                self.shake(0.3);
                return;
            }
            Grip::Street => {}
        }
        self.world.blast(at.x, at.y + 3.0, 10.0, 200.0, vec2(0.0, 300.0));
        self.shockwave(at, 6.0, 44.0, 90.0, 30.0, 700.0, skip);
        if td.grip != Grip::You && (self.player.chest() - at).length() < 32.0 {
            let away = vec2((self.player.chest().x - at.x).signum(), -0.6);
            self.player.hurt(20.0, away * 520.0);
        }
        self.thud(at, 0.85);
        self.kick(vec2(0.0, 1.0), 12.0);
        self.impact(at, 0.05);
        self.cues.push(Cue::Slam(at));
    }

    /// Rip a lump off a building: its cells, relative to the middle.
    fn tear_roof(&mut self, at: Vec2) -> Vec<PCell> {
        let r = 24i32;
        let (cx, cy) = (at.x as i32, at.y as i32 + 8);
        let mut cells = Vec::new();
        for dy in -r..=r {
            for dx in -r..=r {
                let rag = r as f32 - (crate::rng::hash2(dx / 3, dy / 3, 7) % 6) as f32;
                let (x, y) = (cx + dx, cy + dy);
                if ((dx * dx + dy * dy) as f32) > rag * rag || y >= self.world.ground_y || !self.world.inb(x, y) {
                    continue;
                }
                let i = self.world.idx(x, y);
                let m = self.world.mat[i];
                if structural(m) {
                    cells.push(PCell { dx: dx as i16, dy: dy as i16, mat: m, shade: self.world.shade[i], stain: self.world.stain[i] });
                    self.world.set(x, y, AIR);
                }
                self.world.bg[i] = 0;
            }
        }
        if cells.len() < 30 {
            return Vec::new();
        }
        // The ragged edge, and anything it was holding up.
        self.world.blast(cx as f32, cy as f32, r as f32 + 5.0, 240.0, vec2(0.0, -200.0));
        cells
    }

    // ------------------------------------------------------------- the polyp

    fn step_polyps(&mut self, dt: f32) {
        let mut ps = std::mem::take(&mut self.support.polyps);
        for p in ps.iter_mut() {
            p.t += dt;
            p.hit = (p.hit - dt).max(0.0);
            for w in p.whips.iter_mut() {
                w.1 += dt;
            }
            if !self.world.walk_blocked(p.at.x as i32, p.at.y as i32) {
                p.at.y += (300.0 * dt * self.world.grav_at(p.at.y)).min(4.0);
            }
            if p.at.y > self.world.h as f32 {
                p.hp = 0.0;
            }
            // Bullets go into it; it doesn't care for that.
            for q in self.proj.iter_mut() {
                let d = q.pos - p.at;
                if d.x.abs() < 13.0 && d.y < 2.0 && d.y > -40.0 {
                    let dmg = match q.kind {
                        ProjK::Bullet { dmg } | ProjK::Shot { dmg } => dmg,
                        ProjK::Rocket | ProjK::Bomb | ProjK::Bolt => 110.0,
                        _ => continue,
                    };
                    q.life = -1.0;
                    p.hp -= dmg;
                    p.hit = 0.12;
                    self.world.spray_blood(q.pos, vec2(0.0, -1.0), 3, 90.0);
                }
            }
            if self.world.get(p.at.x as i32, p.at.y as i32 - 3) == FIRE {
                p.hp -= dt * 22.0;
                p.hit = 0.1;
            }
            p.cool -= dt;
            if p.t > 0.8 && p.t < POLYP_T && p.cool <= 0.0 {
                p.cool = 0.2;
                let from = p.at - vec2(0.0, 22.0);
                let mut best: Option<(u8, usize, Vec2, f32)> = None;
                let mut take = |k: u8, i: usize, at: Vec2, extra: f32| {
                    let d = (at - from).length() + extra;
                    if d < POLYP_REACH && best.map(|b| d < b.3).unwrap_or(true) {
                        best = Some((k, i, at, d));
                    }
                };
                for (i, q) in self.people.list.iter().enumerate() {
                    if q.alive && !q.gone && !q.held && q.pin.is_none() {
                        take(0, i, q.body.center(), 0.0);
                    }
                }
                for (i, r) in self.rivals.iter().enumerate() {
                    if r.fighting() && r.dormant.is_none() {
                        take(1, i, r.chest(), 0.0);
                    }
                }
                for (i, v) in self.vehicles.list.iter().enumerate() {
                    if !v.gone && !v.exploded && v.state != VState::Held {
                        take(2, i, v.center(), 10.0);
                    }
                }
                if self.player.alive() && self.player.iframes <= 0.0 {
                    // It gives you a little room.
                    take(3, 0, self.player.chest(), 20.0);
                }
                if let Some((k, i, at, _)) = best {
                    p.cool = 0.48;
                    p.next = (p.next + 1) % 3;
                    p.whips[p.next] = (at, 0.0);
                    self.cues.push(Cue::Whoosh(from));
                    let away = vec2((at.x - from.x).signum(), 0.0);
                    match k {
                        0 => {
                            let aim = at + vec2(0.0, self.rng.sym() * 9.0);
                            self.ship_harm(i, aim, away * 520.0 + vec2(0.0, -280.0), 46.0);
                            self.people.shake_morale(at, 220.0, 0.12, &self.world);
                        }
                        1 => {
                            self.rivals[i].hurt(20.0, away * 260.0);
                        }
                        2 => self.vehicles.list[i].hurt(60.0, away * 240.0 + vec2(0.0, -120.0), true),
                        _ => {
                            self.player.hurt(11.0, away * 300.0 + vec2(0.0, -140.0));
                        }
                    }
                    self.cues.push(Cue::Punch(at));
                }
            }
            if p.hp <= 0.0 && p.t < POLYP_T + 2.0 {
                p.t = POLYP_T + 5.0;
                let c = p.at - vec2(0.0, 16.0);
                self.world.gibs(c, vec2(0.0, -200.0), 34, 0x8a3850);
                self.world.spray_blood(c, vec2(0.0, -1.0), 40, 260.0);
                self.world.splat(p.at, 14.0, 200);
                self.cues.push(Cue::Splat(c));
                self.shake(0.2);
            }
        }
        ps.retain(|p| p.t < POLYP_T + 1.2);
        self.support.polyps = ps;
    }

    /// Your own blows can take a polyp apart (`resolve`), and so can a blast (`explode`).
    pub(crate) fn support_struck(&mut self, at: Vec2, r: f32, dmg: f32) {
        for p in self.support.polyps.iter_mut() {
            let c = vec2(p.at.x, at.y.clamp(p.at.y - 34.0, p.at.y));
            if (c - at).length() < r + 9.0 && dmg > 0.0 {
                p.hp -= dmg;
                p.hit = 0.15;
            }
        }
    }

    // ------------------------------------------------------------- the eclipse

    fn begin_eclipse(&mut self) {
        if self.support.eclipse <= 0.0 {
            self.support.dark_was = self.dark_to;
        }
        self.support.eclipse = ECLIPSE_T;
        let c = self.player.chest();
        self.ship_seen(vec2(c.x, -400.0), Call::Eclipse);
        // They lose you.
        self.heat.last_known = None;
        self.heat.unseen = self.heat.unseen.max(15.0);
        self.exposed_t = 0.0;
        self.recog = 0.0;
        for p in self.people.list.iter_mut().filter(|p| p.standing() && (p.x - c.x).abs() < 1000.0) {
            if p.role.is_force() {
                p.morale -= 0.45;
                p.job = None;
            } else {
                p.fear = p.fear.max(0.9);
                p.danger = vec2(p.x + self.rng.sym() * 40.0, 0.0);
            }
        }
        self.cues.push(Cue::Groan(c));
        self.cues.push(Cue::PowerDown(c));
        self.cues.push(Cue::Rumble(c, 1.0));
        self.shake(0.35);
        self.banner = Some(("ECLIPSE".into(), "Everything under it belongs to you.".into(), 2.2));
    }

    fn step_eclipse(&mut self, dt: f32) {
        let s = &mut self.support;
        let was = s.eclipse;
        s.eclipse -= dt;
        if (self.dark_to - 1.0).abs() > 0.001 {
            s.dark_was = self.dark_to;
        }
        self.dark_to = 1.0;
        if s.eclipse <= 0.0 {
            s.eclipse = 0.0;
            self.dark_to = s.dark_was;
        }
        if (was / 6.0) as i32 != (s.eclipse / 6.0) as i32 {
            self.cues.push(Cue::Groan(self.player.chest()));
        }
    }
}

/// The cloud hangs: wider than it's tall.
pub fn inside_cloud(c: &Cloud, p: Vec2) -> bool {
    let d = p - c.at;
    vec2(d.x, d.y * 1.5).length() < c.r * if c.t > CLOUD_T - 1.5 { 0.6 } else { 1.0 }
}
