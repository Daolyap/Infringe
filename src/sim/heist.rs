//! What an operation puts on site: DECON's specimens in their cases (and the clock that starts when
//! you take one), the named people who run, and the opportunities you only find by looking. State is
//! `Game::ops`; the generator is in `operations.rs`.

use super::game::{Fx, Game};
use super::gen::District;
use super::mat::*;
use super::operations::{street, Facts, Operation};
use super::people::{Act, Role};
use super::player::{Held, Input};
use super::Cue;
use macroquad::math::{vec2, Vec2};

/// Something worth doing besides, if you come across it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExtraK {
    /// A specimen DECON has mislaid.
    Stray,
    /// Somebody who's selling them your photograph.
    Informer,
    /// A house DECON is living in: bring it down.
    House,
    /// The post they hear you with. Break it and they lose you.
    Post,
}

impl ExtraK {
    pub const ALL: [ExtraK; 4] = [ExtraK::Stray, ExtraK::Informer, ExtraK::House, ExtraK::Post];

    pub fn fits(self, d: District) -> bool {
        match self {
            ExtraK::Stray => true,
            ExtraK::Informer => !d.off_world(),
            ExtraK::House => street(d),
            ExtraK::Post => street(d) || d.off_world(),
        }
    }
    pub fn souls(self) -> u32 {
        match self {
            ExtraK::Stray => 30,
            ExtraK::Informer => 25,
            ExtraK::House => 35,
            ExtraK::Post => 20,
        }
    }
    /// What the HUD asks for once you've found it.
    pub fn ask(self) -> &'static str {
        match self {
            ExtraK::Stray => "Take the mislaid specimen (E)",
            ExtraK::Informer => "Stop the informer talking",
            ExtraK::House => "Bring down the safe house",
            ExtraK::Post => "Smash the listening post",
        }
    }
    fn found(self) -> &'static str {
        match self {
            ExtraK::Stray => "Wait. One of us is in there. They've filed it under stationery.",
            ExtraK::Informer => "That one, in the orange. They've been selling your picture. Don't let them run.",
            ExtraK::House => "DECON sleeps in that one. Orange tape, nice curtains. Take the house away.",
            ExtraK::Post => "That post is how they hear you. Break it and they'll lose you.",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Extra {
    pub k: ExtraK,
    pub at: Vec2,
    pub found: bool,
    pub done: bool,
    /// Got away: no use now.
    pub lost: bool,
    /// The case, person or building it is.
    pub i: usize,
    cells0: u32,
}

/// A specimen in its glass.
#[derive(Clone, Debug)]
pub struct Case {
    /// Its foot, on the floor.
    pub pos: Vec2,
    pub vy: f32,
    pub letter: char,
    pub taken: bool,
    /// You've looked: you know which room.
    pub cased: bool,
    /// Which of us is in it (how it's drawn).
    pub look: u8,
    /// Part of the heist (a stray isn't).
    pub job: bool,
}

#[derive(Clone, Debug)]
pub struct Heist {
    pub need: u32,
    pub got: u32,
    /// Seconds on the clock once the first is out of its glass.
    pub left: Option<f32>,
    pub total: f32,
    /// Where the ship waits (the ground under it).
    pub ship: Vec2,
    /// The stretch of street the job is on.
    pub span: (f32, f32),
    pub lost: bool,
    pub away: bool,
    called: u8,
}

/// Somebody on the list.
#[derive(Clone, Debug)]
pub struct Mark {
    pub i: usize,
    pub name: &'static str,
    pub done: bool,
    pub running: f32,
    /// On the operation's list (an informer isn't).
    pub listed: bool,
}

const NAMES: [&str; 14] = ["GARETH, PROCUREMENT", "DR PAM TILL", "NIGEL FROM NETS", "BEV, RISK", "THE OTHER GARETH", "COL. FENWICK (RET.)", "SANDRA, SAMPLES", "KEITH WITH THE KEYS", "MISS OBE", "DR IVOR SPLEEN", "THE CONSULTANT", "TREV, LOGISTICS", "PROF. UMBER", "HEAD OF HEADS"];

/// State for one descent (`Game::ops`).
#[derive(Clone, Default)]
pub struct Ops {
    pub active: bool,
    /// The ground here is already ours.
    pub infested: bool,
    pub heist: Option<Heist>,
    pub cases: Vec<Case>,
    pub marks: Vec<Mark>,
    pub extras: Vec<Extra>,
    pub grade: u8,
    named: usize,
    t: f32,
}

impl Ops {
    /// Unfound opportunities.
    pub fn hidden(&self) -> usize {
        self.extras.iter().filter(|e| !e.found).count()
    }
}

/// How close you have to be to a case to reach into it.
pub const REACH: f32 = 26.0;
/// How high the ship hangs while it waits.
pub const SHIP_UP: f32 = 132.0;

// Tips (bits of the profile's; the low ones are in `game::tip`).
const TIP_HEIST: u32 = 28;
const TIP_LOOK: u32 = 29;

impl Game {
    /// Room for a case on a floor: nothing in it, something under it.
    fn case_fits(&self, x: i32, fy: i32, strict: bool) -> bool {
        for dx in -6..=6 {
            for dy in 1..=22 {
                let (cx, cy) = (x + dx, fy - dy);
                if !self.world.inb(cx, cy) || self.world.walk_blocked(cx, cy) || strict && self.world.get(cx, cy) != AIR {
                    return false;
                }
            }
        }
        (-4..=4).step_by(4).all(|dx| self.case_floor(x + dx, fy))
    }

    fn case_floor(&self, x: i32, y: i32) -> bool {
        self.world.body_blocked(x, y) || self.world.walk_blocked(x, y) || self.world.slab(x, y)
    }

    /// A floor in a building, clear enough for a case.
    fn case_room(&mut self, b: usize) -> Option<Vec2> {
        let b = self.world.buildings[b].clone();
        let top = (b.storeys as i32).clamp(1, 5);
        let first = self.rng.int(0, top);
        for strict in [true, false] {
            for k in 0..top {
                let fy = b.ground - (first + k) % top * b.storey_h;
                for _ in 0..24 {
                    let x = self.rng.int(b.x0 + 14, (b.x1 - 13).max(b.x0 + 15));
                    if self.case_fits(x, fy, strict) {
                        return Some(vec2(x as f32, fy as f32));
                    }
                }
            }
        }
        None
    }

    /// A clear bit of open ground near `x`.
    fn case_ground(&self, x: f32) -> Vec2 {
        for k in 0..160 {
            let o = (k / 2 * 9) as f32 * if k % 2 == 0 { 1.0 } else { -1.0 };
            let cx = (x + o).clamp(self.road.0 + 40.0, self.road.1 - 60.0);
            if !self.outdoors(cx) {
                continue;
            }
            // The floor nearest street level, whatever's over it (a tunnel roof, a hull).
            let (x, gy) = (cx as i32, self.world.ground_y);
            if let Some(y) = (30..self.world.h - 8).filter(|y| self.world.walk_blocked(x, *y) && !self.world.walk_blocked(x, *y - 1) && self.case_fits(x, *y, false)).min_by_key(|y| (*y - gy).abs()) {
                return vec2(cx, y as f32);
            }
        }
        vec2(x.clamp(self.road.0 + 40.0, self.road.1 - 60.0), self.ground())
    }

    fn outdoors(&self, x: f32) -> bool {
        !self.world.buildings.iter().any(|b| x > b.x0 as f32 - 14.0 && x < b.x1 as f32 + 14.0)
    }

    fn ops_grade(&self) -> u8 {
        // Before `begin_op` has run, the directive knows.
        self.dir.as_ref().and_then(|d| d.def.escalate).map(|e| ((e - 0.9) / 0.12).round().clamp(1.0, 8.0) as u8).unwrap_or(1)
    }

    /// Put the specimens out, with someone on each: `need` of them wanted, `spare` besides.
    pub(crate) fn start_heist(&mut self, need: u32, spare: u32) {
        if self.ops.heist.is_some() {
            return;
        }
        let total = (need + spare).max(1) as usize;
        let len = self.road.1 - self.road.0;
        let span = (2300.0 + 250.0 * (total as f32 - 3.0)).min(len * 0.6);
        let x0 = self.road.0 + self.rng.range(560.0, 1000.0).min((len - span) * 0.5);
        // One to a stretch of the street, so there's a route to plan.
        let at = |k: usize| x0 + span * k as f32 / total as f32;
        for k in 0..total {
            let (a, b) = (at(k), at(k + 1));
            let mut here: Vec<usize> = Vec::new();
            for (i, w) in self.world.buildings.iter().enumerate() {
                if w.x1 - w.x0 > 60 && (a..b).contains(&((w.x0 + w.x1) as f32 * 0.5)) {
                    here.push(i);
                }
            }
            let mut pos = None;
            while pos.is_none() && !here.is_empty() {
                let i = here.remove(self.rng.int(0, here.len() as i32) as usize);
                pos = self.case_room(i);
            }
            let pos = pos.unwrap_or_else(|| self.case_ground((a + b) * 0.5));
            let look = self.rng.int(0, 6) as u8;
            self.ops.cases.push(Case { pos, vy: 0.0, letter: (b'A' + k as u8) as char, taken: false, cased: false, look, job: true });
            self.guard(pos, 1 + (self.ops_grade() >= 3) as usize);
        }
        // The ship waits over open ground: past the far end, or halfway if it's feeling kind.
        let want = if self.rng.chance(0.65) { x0 + span + 160.0 } else { x0 + span * 0.5 };
        let ship = self.case_ground(want.min(self.road.1 - 120.0));
        let secs = (46.0 + 7.0 * need as f32 + span / 120.0 - 2.0 * self.ops_grade() as f32).clamp(60.0, 90.0).round();
        self.ops.heist = Some(Heist { need, got: 0, left: None, total: secs, ship, span: (x0 - 60.0, (x0 + span).max(ship.x) + 60.0), lost: false, away: false, called: 0 });
        self.tip(TIP_HEIST, "Walk about. Nobody minds a face like that one. Find the glass, and open the walls between. The clock only starts when you take one.");
    }

    fn guard(&mut self, at: Vec2, n: usize) {
        let decon = self.hunters > 0;
        let b = self.world.buildings.iter().find(|b| at.x > b.x0 as f32 && at.x < b.x1 as f32).map(|b| (b.x0 as f32 + 8.0, b.x1 as f32 - 8.0));
        for k in 0..n {
            let x = at.x + if k % 2 == 0 { 18.0 } else { -18.0 };
            let i = self.people.spawn(if decon && k == 0 { Role::Netter } else { Role::Armed }, x, at.y - 1.0);
            let p = &mut self.people.list[i];
            p.indoors = b.is_some();
            let (a, b) = b.unwrap_or((at.x - 60.0, at.x + 60.0));
            p.xmin = a.max(at.x - 44.0);
            p.xmax = b.min(at.x + 44.0).max(p.xmin + 6.0);
            p.x = p.x.clamp(p.xmin, p.xmax);
            p.ammo = if p.role.is_hunter() { 99 } else { 24 };
        }
    }

    /// Everything an operation adds to the town it's set in.
    pub fn begin_op(&mut self, op: &Operation) {
        self.ops.active = true;
        self.ops.grade = op.grade;
        if op.infested {
            self.infest();
        }
        let n = op.extras.len().max(1) as f32;
        for (k, e) in op.extras.iter().enumerate() {
            let len = (self.road.1 - self.road.0).min(5200.0);
            let x = self.road.0 + len * (0.22 + 0.62 * (k as f32 + self.rng.range(0.2, 0.8)) / n);
            self.place_extra(*e, x);
        }
    }

    /// Ground that's already ours: the people in it are too, mostly.
    pub fn infest(&mut self) {
        self.ops.infested = true;
        for i in 0..self.people.list.len() {
            if self.people.list[i].role == Role::Civ && self.rng.chance(0.45) {
                let p = &mut self.people.list[i];
                p.role = Role::Believer;
                p.shirt = 0x4a7a70;
                p.pants = 0x32504a;
            }
        }
    }

    /// The building nearest `x`, at least `min` wide and still up.
    fn house_near(&self, x: f32, min: i32) -> Option<usize> {
        let far = |i: &usize| ((self.world.buildings[*i].x0 + self.world.buildings[*i].x1) as f32 * 0.5 - x).abs();
        let ok = |i: &usize| {
            let b = &self.world.buildings[*i];
            b.x1 - b.x0 >= min && !b.toppled && !b.name.starts_with("DEPT")
        };
        (0..self.world.buildings.len()).filter(ok).min_by(|a, b| far(a).total_cmp(&far(b)))
    }

    pub fn place_extra(&mut self, k: ExtraK, x: f32) {
        let mut e = Extra { k, at: vec2(x, self.ground()), found: false, done: false, lost: false, i: 0, cells0: 0 };
        match k {
            ExtraK::Stray => {
                let pos = self.house_near(x, 60).and_then(|b| self.case_room(b)).unwrap_or_else(|| self.case_ground(x));
                e.at = pos;
                e.i = self.ops.cases.len();
                let look = self.rng.int(0, 6) as u8;
                self.ops.cases.push(Case { pos, vy: 0.0, letter: '?', taken: false, cased: false, look, job: false });
            }
            ExtraK::Informer => {
                e.i = self.ops.marks.len();
                let p = self.add_mark(x, false);
                e.at = self.people.list[p].chest();
            }
            ExtraK::House => {
                let Some(b) = self.house_near(x, 80) else { return };
                e.i = b;
                let b = &self.world.buildings[b];
                e.at = vec2((b.x0 + b.x1) as f32 * 0.5, b.ground as f32);
                let door = vec2(b.x0 as f32 - 24.0, b.ground as f32);
                self.guard(door, 2);
            }
            ExtraK::Post => {
                // Real metal, like a lamp post: anything that breaks it breaks it.
                // Clear of trees and awnings.
                let clear = |g: &Game, at: Vec2| (-7..=7).all(|dx| (1..46).all(|dy| g.world.get(at.x as i32 + dx, at.y as i32 - dy) == AIR));
                e.at = (0..60).map(|k| self.case_ground(x + (k / 2) as f32 * 14.0 * if k % 2 == 0 { 1.0 } else { -1.0 })).find(|at| clear(self, *at)).unwrap_or_else(|| self.case_ground(x));
                let (cx, gy) = (e.at.x as i32, e.at.y as i32);
                for y in gy - 40..gy {
                    let hw = if y < gy - 32 { 4 } else { 1 };
                    for dx in -hw..=hw {
                        if self.world.get(cx + dx, y) == AIR {
                            self.world.set(cx + dx, y, POST);
                            e.cells0 += 1;
                        }
                    }
                }
            }
        }
        self.ops.extras.push(e);
    }

    /// Somebody with a name and a reason to run, out walking near `x`.
    fn add_mark(&mut self, x: f32, listed: bool) -> usize {
        let at = self.case_ground(x);
        let i = self.people.spawn(Role::Civ, at.x, at.y);
        let p = &mut self.people.list[i];
        p.xmin = self.road.0 + 30.0;
        p.xmax = self.road.1 - 30.0;
        // An orange scarf, near enough.
        p.shirt = 0xd86a28;
        p.hp = 70.0;
        p.max_hp = 70.0;
        p.film_k = 1.0;
        p.called = true;
        let name = if listed { NAMES[(self.ops.named + self.people.list[i].hair as usize) % NAMES.len()] } else { "THE INFORMER" };
        self.ops.named += listed as usize;
        self.ops.marks.push(Mark { i, name, done: false, running: 0.0, listed });
        i
    }

    /// Put `n` people from the list out on the street.
    pub(crate) fn start_marks(&mut self, n: u32) {
        if self.ops.marks.iter().any(|m| m.listed && !m.done) {
            return;
        }
        self.ops.named = self.rng.int(0, 14) as usize;
        let you = self.player.m.pos.x;
        for k in 0..n {
            let s = if k % 2 == 0 { 1.0 } else { -1.0 };
            let far = 330.0 + 260.0 * k as f32 + self.rng.range(0.0, 120.0);
            let mut x = you + s * far;
            if x < self.road.0 + 120.0 || x > self.road.1 - 120.0 {
                x = you - s * (far + 130.0);
            }
            self.add_mark(x, true);
        }
    }

    /// E at a case: it's yours. The first of the job's starts the clock.
    pub(crate) fn take_case(&mut self) -> bool {
        if self.player.held != Held::None || self.player.busy() {
            return false;
        }
        let c = self.player.chest();
        let Some(i) = self.ops.cases.iter().position(|k| !k.taken && (k.pos - vec2(0.0, 11.0) - c).length() < REACH) else { return false };
        self.ops.cases[i].taken = true;
        self.ops.cases[i].cased = true;
        let (at, job) = (self.ops.cases[i].pos - vec2(0.0, 12.0), self.ops.cases[i].job);
        self.cues.push(Cue::Glass(at));
        self.cues.push(Cue::Absorb(at));
        self.fx.push(Fx::Ring { at, r: 3.0, max: 40.0, t: 0.35, col: 0x40e0c8 });
        self.shot_worth(18.0);
        if !job {
            self.bonus_text(c - vec2(0.0, 46.0), "MISLAID NO LONGER", 0x40e0c8);
            return true;
        }
        self.count("case", 1.0);
        let Some(h) = &mut self.ops.heist else { return true };
        h.got += 1;
        let (got, need, secs) = (h.got, h.need, h.total);
        if h.left.is_none() && !h.lost {
            h.left = Some(secs);
            self.banner = Some(("THE GLASS IS WIRED".into(), format!("{:.0} seconds until the jets. The rest, then the ship.", secs), 2.4));
            self.cues.push(Cue::QteBad);
            self.cues.push(Cue::Horn(at));
            self.stage_action("stars:3");
            self.news.push("ALARM AT PRIVATE COLLECTION: 'JUST A COLLECTION'".into());
        } else {
            let t = if got < need { format!("{} OF {}", got, need) } else if got == need { "ENOUGH. NOW THE SHIP".into() } else { "ONE MORE FOR LUCK".into() };
            self.bonus_text(c - vec2(0.0, 30.0), &t, 0x40e0c8);
            if got == need {
                self.cues.push(Cue::QteGood);
            }
        }
        true
    }

    /// The ship is already waiting somewhere: it isn't coming to you.
    pub(crate) fn ship_is_waiting(&mut self) -> bool {
        let Some(h) = &self.ops.heist else { return false };
        if h.left.is_none() || h.lost || h.away {
            return false;
        }
        if self.banner.is_none() {
            self.banner = Some(("GO TO THE SHIP".into(), "It's waiting where it said it would. It won't come to an alarm.".into(), 1.6));
        }
        true
    }

    /// Where a goal of the operation's is, for the arrow.
    pub(crate) fn ops_marker(&self, what: &str) -> Option<Vec2> {
        match what {
            "away" => self.ops.heist.as_ref().filter(|h| h.left.is_some() && h.got >= h.need && !h.away).map(|h| h.ship - vec2(0.0, 20.0)),
            "marked" => {
                let you = self.player.chest();
                let near = |m: &&Mark| (self.people.list[m.i].chest() - you).length();
                self.ops.marks.iter().filter(|m| m.listed && !m.done).min_by(|a, b| near(a).total_cmp(&near(b))).map(|m| self.people.list[m.i].chest())
            }
            _ => None,
        }
    }

    /// Once a tick, last of the systems. `dt` is world time, so Time Bend slows their clock too.
    pub(crate) fn step_ops(&mut self, inp: &Input, dt: f32) {
        if self.ops.cases.is_empty() && self.ops.marks.is_empty() && self.ops.extras.is_empty() {
            return;
        }
        self.ops.t += dt;
        self.step_cases(dt);
        self.step_marks(dt);
        self.step_extras();
        self.step_clock(inp, dt);
    }

    fn step_cases(&mut self, dt: f32) {
        let c = self.player.chest();
        let mut near = None;
        for i in 0..self.ops.cases.len() {
            if self.ops.cases[i].taken {
                continue;
            }
            // They're built for re-entry: if the floor goes, the case goes down with it.
            let (x, y) = (self.ops.cases[i].pos.x as i32, self.ops.cases[i].pos.y as i32);
            let held = (-4..=4).step_by(4).any(|dx| self.case_floor(x + dx, y));
            let k = &mut self.ops.cases[i];
            if held {
                k.vy = 0.0;
            } else if k.pos.y < self.world.h as f32 - 12.0 {
                k.vy = (k.vy + 900.0 * self.world.grav_k * dt).min(170.0);
                k.pos.y += k.vy * dt;
            }
            let at = k.pos - vec2(0.0, 11.0);
            let d = (at - c).length();
            if !k.cased && d < 200.0 && (d < 60.0 || self.world.line_of_sight(c, at)) {
                let k = &mut self.ops.cases[i];
                k.cased = true;
                let say = if k.letter == '?' { "SOMEBODY'S LOST PROPERTY".to_string() } else { format!("CASE {}: FOUND", k.letter) };
                self.cues.push(Cue::Ui);
                self.bonus_text(at - vec2(0.0, 22.0), &say, 0x40e0c8);
            }
            if d < REACH && self.player.held == Held::None {
                near = Some(self.ops.cases[i].job);
            }
        }
        if let (Some(job), None) = (near, &self.prompt) {
            let first = job && self.ops.heist.as_ref().map(|h| h.left.is_none() && !h.lost).unwrap_or(false);
            self.prompt = Some((if first { "E   TAKE IT (THE CLOCK STARTS)".into() } else { "E   TAKE IT".into() }, -1.0));
        }
    }

    fn step_marks(&mut self, dt: f32) {
        let you = self.player.chest();
        let seen = !self.player.disguised && self.player.alive();
        for k in 0..self.ops.marks.len() {
            let m = self.ops.marks[k].clone();
            if m.done {
                continue;
            }
            let p = &self.people.list[m.i];
            let at = p.chest();
            if !p.alive || p.gone {
                self.ops.marks[k].done = true;
                if m.listed {
                    self.count("marked", 1.0);
                }
                self.bonus_text(at - vec2(0.0, 24.0), &format!("CROSSED OFF: {}", m.name), 0xffa060);
                self.cues.push(Cue::QteGood);
                continue;
            }
            let d = (at - you).length();
            if (seen && d < 340.0 || m.running > 0.0 && d < 700.0) && p.standing() {
                self.ops.marks[k].running += dt;
                let p = &mut self.people.list[m.i];
                if p.act != Act::Flee || p.t < 0.5 {
                    p.act = Act::Flee;
                    p.t = 3.0;
                }
                p.fear = p.fear.max(1.4);
                p.danger = you;
                if m.running <= 0.0 {
                    self.cues.push(Cue::Scream(at, false));
                    self.bonus_text(at - vec2(0.0, 24.0), "RUNNING", 0xff7050);
                }
            } else if !seen {
                self.ops.marks[k].running = 0.0;
            }
            // Gone for good, unless somebody is acting up in their absence.
            let edge = at.x < self.road.0 + 40.0 || at.x > self.road.1 - 40.0;
            if m.running > 0.0 && !self.people.list[m.i].held && (d > 900.0 || edge && d > 260.0) {
                self.people.list[m.i].gone = true;
                self.ops.marks[k].done = true;
                if m.listed {
                    self.bonus_text(you - vec2(0.0, 40.0), "ONE GOT AWAY. THEY HAVE A DEPUTY.", 0xffa060);
                    let x = you.x + if you.x < (self.road.0 + self.road.1) * 0.5 { 520.0 } else { -520.0 };
                    self.add_mark(x, true);
                } else {
                    for e in self.ops.extras.iter_mut().filter(|e| e.k == ExtraK::Informer && e.i == k) {
                        e.lost = true;
                    }
                }
            }
        }
    }

    fn step_extras(&mut self) {
        let you = self.player.chest();
        for k in 0..self.ops.extras.len() {
            let e = self.ops.extras[k].clone();
            if e.done || e.lost {
                continue;
            }
            let at = match e.k {
                ExtraK::Stray => self.ops.cases[e.i].pos,
                ExtraK::Informer => self.people.list[self.ops.marks[e.i].i].chest(),
                _ => e.at,
            };
            self.ops.extras[k].at = at;
            if !e.found && (at.x - you.x).abs() < 210.0 && self.cut.is_none() && self.ops.t > 6.0 {
                self.ops.extras[k].found = true;
                self.cues.push(Cue::QteGood);
                self.bonus_text(you - vec2(0.0, 34.0), "OPPORTUNITY", 0xffcc66);
                self.say("J-RV7XBH", e.k.found());
                self.tip(TIP_LOOK, "There are things on the side in every town, if you look. They pay, and they wear the place down faster.");
            }
            let done = match e.k {
                ExtraK::Stray => self.ops.cases[e.i].taken,
                ExtraK::Informer => self.ops.marks[e.i].done,
                ExtraK::House => self.world.buildings[e.i].toppled,
                ExtraK::Post if self.tick % 10 == 0 => {
                    let (x, y) = (e.at.x as i32, e.at.y as i32);
                    let left = (y - 40..y).map(|yy| (-4..=4).filter(|dx| self.world.get(x + dx, yy) == POST).count() as u32).sum::<u32>();
                    left * 3 < e.cells0 * 2
                }
                ExtraK::Post => false,
            };
            if done {
                self.ops.extras[k].done = true;
                self.ops.extras[k].found = true;
                self.cues.push(Cue::QteGood);
                self.bonus_text(you - vec2(0.0, 34.0), &format!("OPPORTUNITY TAKEN  +{}", e.k.souls()), 0xffcc66);
                if e.k == ExtraK::Post {
                    // They've no idea where you are.
                    self.heat.points *= 0.35;
                    self.heat.unseen = self.heat.unseen.max(12.0);
                    self.heat.wanted = None;
                    self.recog = 0.0;
                    self.cues.push(Cue::PowerDown(at));
                    self.bonus_text(at - vec2(0.0, 50.0), "THEY'VE LOST YOU", 0x60e0d0);
                }
            }
        }
    }

    fn step_clock(&mut self, inp: &Input, dt: f32) {
        let Some(mut h) = self.ops.heist.clone() else { return };
        if h.away || !self.player.alive() {
            return;
        }
        let Some(was) = h.left else { return };
        let you = self.player.m.pos;
        let t = if self.cut.is_none() { was - dt } else { was };
        h.left = Some(t);
        for (k, (at, line)) in [(30.0, "Thirty seconds. They're over the coast."), (15.0, "Fifteen. I can hear them from here. Leave the rest.")].iter().enumerate() {
            if t < *at && h.called & (1 << k) == 0 {
                h.called |= 1 << k;
                self.say("J-RV7XBH", line);
                self.cues.push(Cue::Jet(you));
            }
        }
        if t < 10.0 && t > 0.0 && was.ceil() > t.ceil() {
            self.cues.push(Cue::QteBeep);
        }
        let there = (you.x - h.ship.x).abs() < 46.0 && you.y > h.ship.y - 190.0;
        if there && h.got >= h.need {
            let more = self.ops.cases.iter().filter(|c| c.job && !c.taken).count();
            if more == 0 || inp.use_p {
                h.away = true;
                let hover = h.ship - vec2(0.0, SHIP_UP);
                self.ops.heist = Some(h);
                self.count("away", 1.0);
                self.cues.push(Cue::QteGood);
                self.call_ship();
                if let Some(e) = &mut self.extract {
                    e.t = (e.kind.beats().0 - 0.05).max(0.0);
                    e.pos = hover;
                }
                return;
            }
            self.prompt = Some((format!("E   GO   ({} still in the glass)", more), -1.0));
        }
        if t <= 0.0 {
            h.left = None;
            h.lost = true;
            self.banner = Some(("TOO LATE".into(), "The ship has gone. Hold R and it'll come back for what you're carrying.".into(), 4.0));
            self.cues.push(Cue::QteBad);
            if !self.district.off_world() && self.district != District::Metro {
                self.stage_action("jets:2");
                if street(self.district) {
                    self.stage_action("barrage:20");
                }
            }
        }
        self.ops.heist = Some(h);
    }

    /// How it went, for the war.
    pub fn op_facts(&self) -> Facts {
        let o = &self.ops;
        let done = o.extras.iter().filter(|e| e.done);
        let d = self.dir.as_ref();
        let won = d.map(|d| d.done).unwrap_or(false) && self.player.alive();
        let over = o.heist.as_ref().filter(|_| won).map(|h| h.got.saturating_sub(h.need)).unwrap_or(0);
        Facts {
            won,
            kills: self.stats.civ_kills + self.stats.force_kills,
            specimens: o.cases.iter().filter(|c| c.taken).count() as u32,
            finds: done.clone().count() as u32,
            find_souls: done.map(|e| e.k.souls()).sum::<u32>() + 25 * over,
            challenges: d.filter(|_| won && self.from_stage == 0).map(|d| d.def.challenges_met(self.stats.time, self.stats.best_style, self.low_hp).count_ones()).unwrap_or(0),
            spare: o.heist.as_ref().and_then(|h| h.left),
        }
    }
}
