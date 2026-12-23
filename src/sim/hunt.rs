//! The hunting sense. Hold it: the world slows and drains, hearts show through walls, and anyone
//! the cursor crosses is marked, on the part it crossed. Let go, and you go between them faster
//! than any of them can turn round. It runs on a meter of its own that killing fills.

use super::arsenal::TIP_SENSE;
use super::body::*;
use super::game::{Fx, Game};
use super::mat::*;
use super::people::{limb_bit, How, Role};
use super::player::{Input, PState, HW, PH};
use super::Cue;
use crate::DT;
use macroquad::math::{vec2, Vec2};

/// Marks you can hold at once.
pub const MARKS: usize = 6;
/// Seconds a full meter lasts, held.
pub const HOLD: f32 = 3.4;
/// What a mark costs of the meter.
pub const COST: f32 = 0.05;
/// The least you need to begin.
pub const LEAST: f32 = 0.2;
/// How far it reaches (cells).
pub const REACH: f32 = 270.0;
/// The meter comes back by itself in about a minute and a half; killing is quicker.
const TRICKLE: f32 = 1.0 / 90.0;
/// Between marks, and at each.
const GO: f32 = 0.08;
const STAY: f32 = 0.13;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    Head,
    Arm,
    Leg,
    Gut,
}

impl Part {
    pub fn name(self) -> &'static str {
        match self {
            Part::Head => "HEAD",
            Part::Arm => "ARM",
            Part::Leg => "LEG",
            Part::Gut => "GUT",
        }
    }
    fn of(bone: usize) -> Part {
        match bone {
            0 => Part::Head,
            3..=6 => Part::Leg,
            7..=10 => Part::Arm,
            _ => Part::Gut,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Prey {
    Person(u32),
    Supe(usize),
}

#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub who: Prey,
    pub part: Part,
    /// The bone under the cursor when it was made.
    pub bone: usize,
    /// You could get there from where you stand.
    pub ok: bool,
    /// Seconds since it was made.
    pub t: f32,
}

/// A blow's trail, for the eye.
#[derive(Clone, Copy, Debug)]
pub struct Slash {
    pub at: Vec2,
    pub dir: Vec2,
    pub t: f32,
    pub part: Part,
}

/// Between letting go and the last blow.
#[derive(Clone, Debug)]
pub struct Flurry {
    pub todo: Vec<Mark>,
    /// The way to the mark you're on, and where you hit it from.
    path: Vec<Vec2>,
    t: f32,
    hit: bool,
    pub hits: u8,
    parts: u8,
    start: Vec2,
    /// The camera takes in all of it.
    pub mid: Vec2,
    pub age: f32,
    at: Vec2,
}

#[derive(Clone, Debug)]
pub struct Sense {
    pub meter: f32,
    pub on: bool,
    /// How far in you are (0-1), for the screen.
    pub k: f32,
    pub marks: Vec<Mark>,
    over: Option<Prey>,
    aim0: Option<Vec2>,
    pub flurry: Option<Flurry>,
    pub slashes: Vec<Slash>,
    /// Where you were a moment ago: (feet, facing, seconds left).
    pub ghosts: Vec<(Vec2, f32, f32)>,
    /// The lines between: (from, to, seconds left).
    pub lines: Vec<(Vec2, Vec2, f32)>,
    lock: f32,
    /// The key it's bound to, for the HUD.
    pub key: &'static str,
    /// Captures: as if the key were down.
    pub held: bool,
    /// Seconds since a kill last fed it.
    pub fed_t: f32,
}

impl Default for Sense {
    fn default() -> Self {
        Sense { meter: 1.0, on: false, k: 0.0, marks: Vec::new(), over: None, aim0: None, flurry: None, slashes: Vec::new(), ghosts: Vec::new(), lines: Vec::new(), lock: 0.0, key: "V", held: false, fed_t: 9.0 }
    }
}

impl Sense {
    pub fn time_k(&self) -> f32 {
        if self.flurry.is_some() {
            0.12
        } else if self.on {
            0.22
        } else {
            1.0
        }
    }

    /// Pick the cursor up and put it down here, crossing nobody on the way.
    pub fn jump(&mut self, at: Vec2) {
        self.aim0 = Some(at);
        self.over = None;
    }

    /// A kill feeds it: more for the armed, hardly at all for its own work.
    pub(crate) fn feed(&mut self, how: How, armed: bool) {
        let k = if how == How::Hunt { 0.015 } else if armed { 0.09 } else { 0.05 };
        self.meter = (self.meter + k).min(1.0);
        self.fed_t = 0.0;
    }
}

impl Game {
    /// Where a mark is now, if there's still something there to hit.
    pub fn mark_at(&self, m: &Mark) -> Option<Vec2> {
        match m.who {
            Prey::Person(id) => {
                let p = self.people.list.iter().find(|p| p.id == id && !p.gone)?;
                let b = &p.body;
                if m.part == Part::Head && (p.headless || b.cut[0]) || m.part != Part::Gut && m.part != Part::Head && b.lost[m.bone] {
                    return None;
                }
                Some(match m.part {
                    Part::Head => b.p[HEAD],
                    Part::Gut => b.center(),
                    _ => {
                        let (a, c) = b.ends[m.bone];
                        (b.p[a] + b.p[c]) * 0.5
                    }
                })
            }
            Prey::Supe(i) => {
                let r = self.rivals.get(i).filter(|r| r.fighting())?;
                Some(match m.part {
                    Part::Head => r.head(),
                    Part::Leg => r.m.pos - vec2(0.0, 8.0),
                    _ => r.chest(),
                })
            }
        }
    }

    fn may_hunt(&self) -> bool {
        self.player.alive()
            && self.qte.is_none()
            && self.extract.is_none()
            && self.duel.is_none()
            && self.cut.is_none()
            && self.finisher.is_none()
            && self.player.net <= 0.0
            && !self.cinematic
            && self.wrecks.drive.is_none()
            && !matches!(self.player.state, PState::Knocked { .. } | PState::Harvest { .. } | PState::Absorb { .. } | PState::Clash)
    }

    /// Real time. The input you get while it's held: you can move, but your hands are waiting.
    pub(crate) fn sense_input(&mut self, inp: &Input) -> Option<Input> {
        if self.arsenal.sense.flurry.is_some() {
            return Some(Input { aim: inp.aim, ..Default::default() });
        }
        let can = self.may_hunt();
        let held = (inp.sense_h || self.arsenal.sense.held) && !inp.call_h;
        if !self.arsenal.sense.on {
            if (inp.sense_p || self.arsenal.sense.held) && held && can && self.arsenal.sense.lock <= 0.0 {
                if self.arsenal.sense.meter < LEAST {
                    let at = self.player.head() - vec2(0.0, 12.0);
                    self.bonus_text(at, "KILL SOMETHING FIRST", 0xa08080);
                    self.cues.push(Cue::QteBad);
                    self.arsenal.sense.lock = 0.4;
                } else {
                    let s = &mut self.arsenal.sense;
                    s.on = true;
                    s.marks.clear();
                    s.over = None;
                    s.aim0 = None;
                    self.cues.push(Cue::Sense(self.player.chest()));
                }
            }
            if !self.arsenal.sense.on {
                return None;
            }
        }
        // Held.
        let s = &mut self.arsenal.sense;
        s.meter = (s.meter - DT / HOLD).max(0.0);
        if !can {
            s.on = false;
            s.marks.clear();
            return None;
        }
        if inp.grab_p && s.marks.pop().is_some() {
            s.meter = (s.meter + COST).min(1.0);
            self.cues.push(Cue::Ui);
        }
        self.sweep(inp.aim);
        if self.tick % 5 == 0 {
            let from = self.player.m.pos;
            let ms = self.arsenal.sense.marks.clone();
            let ok: Vec<bool> = ms.iter().map(|m| self.mark_at(m).and_then(|at| self.way_to(from, at)).is_some()).collect();
            for (m, ok) in self.arsenal.sense.marks.iter_mut().zip(ok) {
                m.ok = ok;
            }
        }
        if !held || self.arsenal.sense.meter <= 0.0 {
            self.arsenal.sense.on = false;
            if self.arsenal.sense.marks.is_empty() {
                self.arsenal.sense.lock = 0.25;
            } else {
                self.begin_flurry();
                return Some(Input { aim: inp.aim, ..Default::default() });
            }
        }
        Some(Input { punch_p: false, punch_h: false, grab_p: false, power_p: false, power_h: false, slam_p: false, use_p: false, ..*inp })
    }

    /// The cursor's path since last tick: whoever it crossed is marked, once a crossing.
    fn sweep(&mut self, aim: Vec2) {
        let a0 = self.arsenal.sense.aim0.replace(aim).unwrap_or(aim);
        let n = ((aim - a0).length() / 2.5).ceil().clamp(1.0, 80.0) as i32;
        let you = self.player.chest();
        for m in self.arsenal.sense.marks.iter_mut() {
            m.t += DT;
        }
        for k in 1..=n {
            let q = a0.lerp(aim, k as f32 / n as f32);
            let mut best: Option<(Prey, usize, f32)> = None;
            for p in self.people.list.iter().filter(|p| p.alive && !p.gone && !p.held) {
                let b = &p.body;
                if (b.p[CHEST] - q).length_squared() > 1600.0 || (b.p[CHEST] - you).length() > REACH {
                    continue;
                }
                // A head's small; give it its due.
                let head = (b.p[HEAD] - q).length() - 4.0;
                let bone = b.nearest_bone(q);
                let (a, c) = b.ends[bone];
                let d = seg_dist(q, b.p[a], b.p[c]) - 1.5;
                let (bone, d) = if head <= d + 0.5 && !p.headless { (0, head) } else { (bone, d) };
                if b.cut[bone] && bone != 2 {
                    continue;
                }
                if d < 2.5 && best.map(|x| d < x.2).unwrap_or(true) {
                    best = Some((Prey::Person(p.id), bone, d));
                }
            }
            for (i, r) in self.rivals.iter().enumerate().filter(|(_, r)| r.fighting() && r.dormant.is_none()) {
                let c = r.chest();
                if (c - q).length() < 20.0 && (c - you).length() < REACH && best.is_none() {
                    let bone = if q.y < c.y - 9.0 { 0 } else if q.y > c.y + 10.0 { 5 } else { 2 };
                    best = Some((Prey::Supe(i), bone, 0.0));
                }
            }
            let s = &mut self.arsenal.sense;
            let who = best.map(|b| b.0);
            if who.is_some() && who != s.over {
                let (who, bone, _) = best.unwrap();
                let part = Part::of(bone);
                if s.marks.len() < MARKS && s.meter > COST && !s.marks.iter().any(|m| m.who == who && m.part == part && (part != Part::Arm && part != Part::Leg || limb_bit(m.bone) == limb_bit(bone))) {
                    // Limbs come off at the shoulder or the hip.
                    let bone = match bone {
                        4 => 3,
                        6 => 5,
                        8 => 7,
                        10 => 9,
                        1 => 2,
                        b => b,
                    };
                    s.meter -= COST;
                    s.marks.push(Mark { who, part, bone, ok: true, t: 0.0 });
                    self.cues.push(Cue::Mark(self.arsenal.sense.marks.len() as u8));
                }
            }
            self.arsenal.sense.over = who;
        }
    }

    /// Could you stand with your feet at `at`?
    fn room_to_stand(&self, at: Vec2) -> bool {
        let (x, y) = (at.x as i32, at.y as i32);
        x > HW + 2 && x < self.world.w - HW - 2 && (1..PH).step_by(3).all(|dy| [-HW, -HW / 2, 0, HW / 2, HW - 1].iter().all(|dx| !self.world.walk_blocked(x + dx, y - dy)))
    }

    /// Nothing but air and glass from one place you'd stand to another.
    fn clear_way(&self, a: Vec2, b: Vec2) -> bool {
        let up = vec2(0.0, -PH as f32 * 0.62);
        [vec2(0.0, 0.0), vec2(0.0, -9.0), vec2(0.0, 8.0)].iter().all(|o| self.world.raycast(a + up + *o, b + up + *o, true).is_none())
    }

    /// A way from your feet at `from` to somewhere you can hit `tp` from: straight, or up and
    /// over. Windows don't count. None if there's a wall you couldn't get round.
    pub fn way_to(&self, from: Vec2, tp: Vec2) -> Option<Vec<Vec2>> {
        let floor = self.floor_below(tp);
        let side = if from.x <= tp.x { -1.0 } else { 1.0 };
        let mut ys = Vec::new();
        if floor - tp.y < 34.0 {
            ys.push(floor);
        }
        ys.push(tp.y + PH as f32 * 0.62);
        for y in ys {
            for (s, d) in [(side, 16.0), (-side, 16.0), (side, 9.0), (-side, 9.0)] {
                let to = vec2(tp.x + s * d, y);
                if !self.room_to_stand(to) || self.world.raycast(to - vec2(0.0, PH as f32 * 0.62), tp, true).is_some() {
                    continue;
                }
                if self.clear_way(from, to) {
                    return Some(vec![from, to]);
                }
                for h in [50.0, 110.0] {
                    let via = vec2((from.x + to.x) * 0.5, from.y.min(to.y) - h);
                    if via.y > PH as f32 + 4.0 && self.clear_way(from, via) && self.clear_way(via, to) {
                        return Some(vec![from, via, to]);
                    }
                }
            }
        }
        None
    }

    fn begin_flurry(&mut self) {
        let start = self.player.m.pos;
        let marks = std::mem::take(&mut self.arsenal.sense.marks);
        let mut mid = start - vec2(0.0, 20.0);
        let mut n = 1.0;
        for m in marks.iter() {
            if let Some(at) = self.mark_at(m) {
                mid += at;
                n += 1.0;
            }
        }
        if self.player.disguised {
            self.reveal();
        }
        self.player.drop_held();
        self.player.flying = false;
        self.arsenal.sense.flurry = Some(Flurry { todo: marks, path: Vec::new(), t: 0.0, hit: true, hits: 0, parts: 0, start, mid: mid / n, age: 0.0, at: start });
        self.cues.push(Cue::Reveal(self.player.chest()));
    }

    /// In place of your own step: real time.
    pub(crate) fn step_flurry(&mut self) {
        let Some(mut f) = self.arsenal.sense.flurry.take() else { return };
        f.t += DT;
        f.age += DT;
        self.player.iframes = 0.3;
        self.player.m.vel = Vec2::ZERO;
        self.player.since_hurt += DT;
        let done = f.path.is_empty() || f.hit && f.t >= GO + STAY;
        if done {
            // The nearest one left that you can get to, from here or from where you began.
            let here = self.player.m.pos;
            let mut next: Option<(usize, Vec<Vec2>, f32)> = None;
            for (i, m) in f.todo.iter().enumerate() {
                let Some(at) = self.mark_at(m) else { continue };
                let d = (at - here).length();
                if next.as_ref().map(|n| d >= n.2).unwrap_or(false) {
                    continue;
                }
                let way = self.way_to(here, at).or_else(|| self.way_to(f.start, at));
                if let Some(w) = way {
                    next = Some((i, w, d));
                }
            }
            let Some((i, way, _)) = next else {
                self.end_flurry(f);
                return;
            };
            let m = f.todo.remove(i);
            f.todo.insert(0, m);
            f.path = way;
            f.t = 0.0;
            f.hit = false;
            self.arsenal.sense.ghosts.push((here, self.player.facing, 0.5));
            for w in f.path.windows(2).map(|w| (w[0], w[1])).collect::<Vec<_>>() {
                let up = vec2(0.0, -PH as f32 * 0.5);
                self.arsenal.sense.lines.push((w.0 + up, w.1 + up, 0.45));
                self.through_glass(w.0, w.1);
            }
            self.cues.push(Cue::Whoosh(here));
        }
        // Along the way.
        let u = (f.t / GO).min(1.0);
        let segs = (f.path.len() - 1) as f32;
        let s = (u * segs).min(segs - 0.001);
        let (i, k) = (s as usize, s.fract());
        let at = if u >= 1.0 { *f.path.last().unwrap() } else { f.path[i].lerp(f.path[i + 1], k) };
        let moved = at - self.player.m.pos;
        self.player.m.pos = at;
        if u < 1.0 && moved.x.abs() > 0.5 {
            self.player.facing = moved.x.signum();
            self.arsenal.sense.ghosts.push((at, self.player.facing, 0.2));
        }
        if !f.hit {
            let m = f.todo[0];
            if let Some(tp) = self.mark_at(&m) {
                let d = (tp - self.player.chest()).normalize_or(vec2(self.player.facing, 0.0));
                self.player.aim = d;
                self.player.facing = if d.x.abs() > 0.05 { d.x.signum() } else { self.player.facing };
                self.player.state = PState::Punch { t: 0.09, kind: 2, hit: true, dir: d };
                if u >= 1.0 {
                    self.hunt_blow(&m, tp, d);
                    f.hits += 1;
                    f.parts |= 1 << m.part as u8;
                    f.at = tp;
                }
            }
            if u >= 1.0 {
                f.hit = true;
                f.todo.remove(0);
            }
        }
        self.arsenal.sense.flurry = Some(f);
    }

    /// Windows on the way go in.
    fn through_glass(&mut self, a: Vec2, b: Vec2) {
        let up = vec2(0.0, -PH as f32 * 0.55);
        let (a, b) = (a + up, b + up);
        let n = ((b - a).length() / 3.0).ceil().max(1.0) as i32;
        let dir = (b - a).normalize_or_zero();
        let mut last = f32::MAX;
        for k in 0..=n {
            let q = a + (b - a) * (k as f32 / n as f32);
            let pane = (-14..=14).step_by(7).any(|dy| self.world.get(q.x as i32, q.y as i32 + dy) == GLASS);
            if pane && (last - k as f32).abs() > 4.0 {
                last = k as f32;
                for dy in [-12.0, 0.0, 12.0] {
                    self.world.blast(q.x, q.y + dy, 9.0, 13.0, dir * 260.0);
                }
                self.cues.push(Cue::Glass(q));
            }
        }
    }

    fn hunt_blow(&mut self, m: &Mark, at: Vec2, d: Vec2) {
        self.arsenal.sense.slashes.push(Slash { at, dir: d, t: 0.5, part: m.part });
        self.shake(0.16);
        self.kick(d, 5.0);
        self.stop(0.025);
        self.player.bloody = (self.player.bloody + 0.08).min(1.0);
        self.bonus_text(at - vec2(0.0, 16.0), m.part.name(), 0xff5040);
        let pw = self.player.mods.power;
        let id = match m.who {
            Prey::Supe(i) => {
                self.rival_hit(i, match m.part {
                    Part::Head => 34.0,
                    Part::Gut => 28.0,
                    _ => 22.0,
                } * pw, d * 260.0);
                self.cues.push(Cue::PunchHeavy(at));
                return;
            }
            Prey::Person(id) => id,
        };
        let Some(i) = self.people.list.iter().position(|p| p.id == id) else { return };
        match m.part {
            Part::Head => {
                // Off, up, and still wondering.
                self.take_off(i, 0, vec2(d.x * 0.5, -0.9), How::Hunt);
                self.cues.push(Cue::Splat(at));
            }
            Part::Arm => {
                self.take_off(i, m.bone, vec2(d.x * 1.2, -0.7), How::Hunt);
                self.cues.push(Cue::Bone(at));
            }
            Part::Leg => {
                // From under them: the rest goes over.
                self.take_off(i, m.bone, vec2(d.x * 1.1, 0.1), How::Hunt);
                let p = &mut self.people.list[i];
                if !p.gone {
                    p.ragdoll = true;
                    p.down_t = 0.0;
                    let h = p.body.p[HEAD];
                    p.body.push(h, vec2(-d.x * 420.0, -120.0), 12.0);
                }
                self.cues.push(Cue::Bone(at));
            }
            Part::Gut => {
                // In, and out the other side.
                self.harm(i, at, d * 760.0 - vec2(0.0, 80.0), 89.0, How::Hunt);
                self.world.spray_blood(at + d * 6.0, d, 70, 420.0);
                self.world.gibs(at + d * 6.0, d * 360.0, 12, 0x8a1a22);
                let p = &mut self.people.list[i];
                p.bleed = p.bleed.max(14.0);
                p.blood -= 55.0;
                if !p.gone {
                    // Folded round it.
                    for k in [HEAD, LFOOT, RFOOT] {
                        let q = p.body.p[k];
                        p.body.push(q, -d * 260.0, 5.0);
                    }
                }
                self.cues.push(Cue::Splat(at));
                self.cues.push(Cue::PunchHeavy(at));
            }
        }
        self.violence_t = 3.0;
        self.incident(at, 1.0);
    }

    /// Time catches up with all of them at once.
    fn end_flurry(&mut self, f: Flurry) {
        let s = &mut self.arsenal.sense;
        s.flurry = None;
        s.marks.clear();
        s.lock = 1.0;
        self.player.state = PState::Free;
        self.player.iframes = 0.5;
        self.player.punch_buf = 0.0;
        if f.hits == 0 {
            let at = self.player.head() - vec2(0.0, 12.0);
            self.bonus_text(at, "NO WAY TO THEM", 0xa08080);
            self.cues.push(Cue::QteBad);
            // Nothing done, nothing owed.
            self.arsenal.sense.meter = (self.arsenal.sense.meter + COST * f.todo.len() as f32).min(1.0);
            return;
        }
        let kinds = f.parts.count_ones();
        for sl in self.arsenal.sense.slashes.clone() {
            self.fx.push(Fx::Ring { at: sl.at, r: 4.0, max: 36.0, t: 0.3, col: 0xb02020 });
        }
        self.impact(f.at, 0.07);
        self.shake(0.7);
        self.cues.push(Cue::SuperHit(f.at));
        self.slowmo = self.slowmo.max(0.35);
        self.slow_k = 0.45;
        self.zoom = 0.06;
        // It's the variety they like.
        let line = match (f.hits, kinds) {
            (1, _) => "",
            (_, 1) => "NO IMAGINATION",
            (_, 4) => "ONE OF EVERYTHING",
            (_, 3) => "A NICE SELECTION",
            _ => "ASSORTED",
        };
        self.style.add_bonus(14.0 * f.hits as f32 * kinds as f32);
        if !line.is_empty() {
            let at = self.player.head() - vec2(0.0, 24.0);
            self.bonus_text(at, line, if kinds > 1 { 0xffd060 } else { 0x909090 });
        }
    }

    pub(crate) fn step_sense(&mut self) {
        let s = &mut self.arsenal.sense;
        let to = if s.on || s.flurry.is_some() { 1.0 } else { 0.0 };
        s.k += (to - s.k) * (DT * if to > 0.5 { 14.0 } else { 7.0 }).min(1.0);
        if to == 0.0 && s.k < 0.01 {
            s.k = 0.0;
        }
        s.lock = (s.lock - DT).max(0.0);
        s.fed_t += DT;
        if !s.on && s.flurry.is_none() {
            s.meter = (s.meter + DT * TRICKLE).min(1.0);
        }
        for x in s.slashes.iter_mut() {
            x.t -= DT;
        }
        for x in s.ghosts.iter_mut() {
            x.2 -= DT;
        }
        for x in s.lines.iter_mut() {
            x.2 -= DT;
        }
        s.slashes.retain(|x| x.t > 0.0);
        s.ghosts.retain(|x| x.2 > 0.0);
        s.lines.retain(|x| x.2 > 0.0);
        if self.tick % 30 == 0 && self.tips & (1 << TIP_SENSE) == 0 && self.lines.is_empty() && !self.player.disguised && self.arsenal.sense.meter > 0.9 {
            let c = self.player.chest();
            let n = self.people.list.iter().filter(|p| p.standing() && p.role.is_force() && p.role != Role::Believer && (p.chest() - c).length() < 260.0).count();
            if n >= 3 {
                let s = format!("Too many hands with guns in them. Hold {}, draw the cursor over the parts you'd like, and let go.", self.arsenal.sense.key);
                self.tip(TIP_SENSE, &s);
            }
        }
    }
}
