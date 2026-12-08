//! Takedowns with quick-time prompts (the 3D game's clash, ported).
//!
//! Piledriver: E on an OPEN, staggered or BROKEN rival. LMB strikes, SPACE
//! carries it up (or THROUGH THE WALL when a building is close ahead), RMB
//! at the top dives it head first into the street. A miss and it turns it
//! round: thrown, or slammed from the air.
//! Pound: the rival's own, at the end of a grab-carry under open sky; one
//! RMB prompt to reverse it.
//! Finisher: E on an officer, soldier or gang member in front of you: one
//! LMB prompt, then lifted overhead and spiked head first.
//! Time slows while a prompt waits (`Game::slow_k`).

use super::game::{Cue, Game};
use super::people::{People, CHEST, HEAD};
use super::player::{Input, H};
use super::rival::Mode;
use super::world::DT;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Key {
    Lmb,
    Space,
    Rmb,
}

impl Key {
    pub fn label(self) -> &'static str {
        match self {
            Key::Lmb => "LMB",
            Key::Space => "SPACE",
            Key::Rmb => "RMB",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum CKind {
    Piledriver,
    Pound,
    Finisher(u32),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Strike,
    Lift,
    Rise,
    Top,
    Dive,
    Drive,
    Spike,
}

pub struct Clash {
    pub kind: CKind,
    pub phase: Phase,
    pub t: f32,
    pub prompt: Option<Key>,
    /// What the prompt says (THROUGH THE WALL, REVERSE, ...).
    pub label: &'static str,
    pub dir: f32,
    pub wall: bool,
    /// The rival is the one on top (pound) or under you.
    pub you_on_top: bool,
    last: [bool; 3],
}

/// Seconds of game time a prompt waits (time runs at `SLOW` meanwhile, so
/// about a second of real time).
pub const WINDOW: f32 = 0.32;
pub const SLOW: f32 = 0.3;
const RISE_S: f32 = 0.38;
const DRIVE_S: f32 = 0.5;

impl Game {
    /// How fast the world should run for the front end (prompts slow it).
    pub fn slow_k(&self) -> f32 {
        match &self.clash {
            Some(c) if c.prompt.is_some() => SLOW,
            _ if self.read_t > 0.0 => 0.22,
            _ if self.finisher > 0.0 => super::game::FINISHER_K,
            _ => 1.0,
        }
    }

    /// What E would do right now (the HUD's hint).
    pub fn takedown_hint(&self) -> Option<&'static str> {
        if self.clash.is_some() || self.held != super::game::Held::None {
            return None;
        }
        if let Some(r) = &self.rival {
            if r.corpse.is_some() {
                return None;
            }
            let (rx, ry) = r.chest();
            let (px, py) = self.player.chest();
            if (rx - px).abs() < 44.0 && (ry - py).abs() < 50.0 && (r.is_open() || r.mode == Mode::Broken) {
                return Some("TAKEDOWN");
            }
        }
        if self.powers.current == super::powers::Power::Strength && self.finisher_target().is_some() {
            return Some("FINISH");
        }
        None
    }

    fn finisher_target(&self) -> Option<u32> {
        let (px, py) = self.player.chest();
        let f = self.player.facing;
        self.people
            .list
            .iter()
            .filter(|p| p.alive && p.role.fights() && p.state == super::people::State::Up && !p.held)
            .filter(|p| {
                let (x, y) = p.centre();
                let d = (x - px) * f;
                d > -4.0 && d < 34.0 && (y - py).abs() < 30.0
            })
            .map(|p| p.id)
            .next()
    }

    /// Your turn in a clash; returns true while one runs (your other verbs wait).
    pub(crate) fn clash_step(&mut self, inp: &Input) -> bool {
        let e_pressed = inp.use_ && !self.last_use;
        if self.clash.is_none() {
            if !e_pressed || self.player.down || self.player.carried || self.held != super::game::Held::None {
                return false;
            }
            match self.takedown_hint() {
                Some("TAKEDOWN") => self.begin_piledriver(),
                Some("FINISH") => {
                    if let Some(id) = self.finisher_target() {
                        self.begin_finisher(id);
                    }
                }
                _ => return false,
            }
            if let Some(c) = self.clash.as_mut() {
                c.last = [inp.punch, inp.jump, inp.grab];
            }
            return self.clash.is_some();
        }
        let mut c = self.clash.take().unwrap();
        c.t += DT;
        let keys = [inp.punch, inp.jump, inp.grab];
        let pressed: Vec<Key> = [Key::Lmb, Key::Space, Key::Rmb].iter().enumerate().filter(|(i, _)| keys[*i] && !c.last[*i]).map(|(_, k)| *k).collect();
        c.last = keys;
        // A prompt: the right key in time, or it goes wrong.
        if let Some(want) = c.prompt {
            if pressed.contains(&want) {
                c.prompt = None;
                self.cues.push(Cue::QteOk);
                self.clash_advance(&mut c);
            } else if !pressed.is_empty() || c.t > WINDOW {
                self.cues.push(Cue::QteFail);
                self.clash_fail(c);
                return true;
            }
        } else {
            self.clash_move(&mut c);
        }
        if self.clash_done {
            self.clash_done = false;
            self.player.carried = false;
            return true;
        }
        self.clash_place(&c);
        self.clash = Some(c);
        true
    }

    fn begin_piledriver(&mut self) {
        let Some(r) = self.rival.as_mut() else { return };
        r.mode = Mode::Held;
        let dir = (r.body.x - self.player.x).signum();
        self.player.carried = true;
        self.player.flying = false;
        self.player.facing = if dir == 0.0 { 1.0 } else { dir };
        self.clash = Some(Clash { kind: CKind::Piledriver, phase: Phase::Strike, t: 0.0, prompt: Some(Key::Lmb), label: "STRIKE", dir: self.player.facing, wall: false, you_on_top: true, last: [true; 3] });
        self.cues.push(Cue::Prompt);
    }

    pub(crate) fn begin_pound(&mut self) {
        let dir = self.rival.as_ref().map(|r| r.body.facing).unwrap_or(1.0);
        self.player.carried = true;
        self.clash = Some(Clash { kind: CKind::Pound, phase: Phase::Rise, t: 0.0, prompt: None, label: "", dir, wall: false, you_on_top: false, last: [true; 3] });
        self.wanted.notes.push("IT TAKES YOU UP".into());
    }

    fn begin_finisher(&mut self, id: u32) {
        let Some(p) = self.people.list.iter_mut().find(|p| p.id == id) else { return };
        p.held = true;
        p.goal_x = None;
        let dir = (p.x - self.player.x).signum();
        self.player.carried = true;
        self.clash = Some(Clash { kind: CKind::Finisher(id), phase: Phase::Strike, t: 0.0, prompt: Some(Key::Lmb), label: "FINISH", dir: if dir == 0.0 { 1.0 } else { dir }, wall: false, you_on_top: true, last: [true; 3] });
        self.cues.push(Cue::Prompt);
    }

    /// A prompt was met: on to the next phase.
    fn clash_advance(&mut self, c: &mut Clash) {
        c.t = 0.0;
        match (c.kind, c.phase) {
            (CKind::Piledriver, Phase::Strike) => {
                if let Some(r) = self.rival.as_mut() {
                    r.pool = (r.pool - 8.0).max(1.0);
                }
                let (x, y) = self.player.chest();
                self.cues.push(Cue::Hit { x: x + c.dir * 14.0, y, heavy: true });
                self.hitstop = self.hitstop.max(0.06);
                c.phase = Phase::Lift;
                c.wall = self.wall_ahead(c.dir);
                c.label = if c.wall { "THROUGH THE WALL" } else { "LIFT" };
                c.prompt = Some(Key::Space);
                self.cues.push(Cue::Prompt);
            }
            (CKind::Piledriver, Phase::Lift) => {
                c.phase = if c.wall { Phase::Drive } else { Phase::Rise };
            }
            (CKind::Piledriver, Phase::Top) | (CKind::Pound, Phase::Top) => {
                c.phase = Phase::Dive;
                c.you_on_top = true;
                if c.kind == CKind::Pound {
                    self.wanted.notes.push("REVERSED".into());
                }
            }
            (CKind::Finisher(_), Phase::Strike) => {
                c.phase = Phase::Rise;
            }
            _ => {}
        }
    }

    /// Phases without a prompt: the moves themselves.
    fn clash_move(&mut self, c: &mut Clash) {
        match c.phase {
            Phase::Rise => {
                // Up, smashing through anything overhead.
                let (px, py) = (self.player.x, self.player.y);
                let top = py - H as f32 - 30.0;
                if matches!(self.world.get(px as i32, top as i32).kind(), super::material::Kind::Solid) {
                    let broke = self.world.damage(px, top, 16.0, 1400.0, (0.0, -300.0));
                    if broke > 0 {
                        self.bodies.check(px as i32 - 40, top as i32 - 40, px as i32 + 40, top as i32 + 40);
                    }
                }
                let rise = if matches!(c.kind, CKind::Finisher(_)) { 260.0 } else { 560.0 };
                self.player.y -= rise * DT;
                let end = if matches!(c.kind, CKind::Finisher(_)) { 0.22 } else { RISE_S };
                if c.t > end {
                    c.t = 0.0;
                    if let CKind::Finisher(_) = c.kind {
                        c.phase = Phase::Spike;
                    } else {
                        c.phase = Phase::Top;
                        c.prompt = Some(Key::Rmb);
                        c.label = if c.kind == CKind::Pound { "REVERSE" } else { "SLAM" };
                        self.cues.push(Cue::Prompt);
                    }
                }
            }
            Phase::Dive | Phase::Spike => {
                let speed = if c.phase == Phase::Spike { 700.0 } else { 1300.0 };
                // The one underneath hits first.
                let under = if c.phase == Phase::Dive && c.you_on_top { H as f32 * 0.8 } else { 0.0 };
                let floor = self.floor_under(self.player.x, self.player.y + under + 1.0);
                let ny = self.player.y + speed * DT;
                if ny + under >= floor {
                    self.player.y = floor - 0.01 - under;
                    self.clash_impact(c);
                } else {
                    self.player.y = ny;
                }
            }
            Phase::Drive => {
                let (px, py) = self.player.chest();
                self.player.x += c.dir * 900.0 * DT;
                let at = px + c.dir * 30.0;
                let broke = self.world.damage(at, py, 20.0, 1500.0, (c.dir * 700.0, -120.0));
                self.world.damage(at, py - 20.0, 16.0, 1200.0, (c.dir * 600.0, -100.0));
                if broke > 0 {
                    self.bodies.check(at as i32 - 60, py as i32 - 60, at as i32 + 60, py as i32 + 60);
                    if broke > 40 {
                        self.cues.push(Cue::Crash { x: at, y: py, big: true });
                    }
                }
                self.player.x = self.player.x.clamp(20.0, self.world.w as f32 - 20.0);
                if c.t > DRIVE_S {
                    // It drops in the rubble.
                    let dir = c.dir;
                    if let Some(r) = self.rival.as_mut() {
                        r.pool -= 36.0;
                        r.mode = Mode::Stagger;
                        r.t = 0.0;
                        r.body.vx = dir * 300.0;
                        r.body.vy = -100.0;
                    }
                    self.rival_check_broken(dir);
                    self.hitstop = self.hitstop.max(0.12);
                    self.clash_done = true;
                }
            }
            _ => {}
        }
    }

    /// The landing of a dive or a spike.
    fn clash_impact(&mut self, c: &Clash) {
        let (x, y) = (self.player.x, self.player.y);
        match c.kind {
            CKind::Finisher(id) => {
                if let Some(p) = self.people.list.iter_mut().find(|p| p.id == id) {
                    p.held = false;
                    p.blamed = true;
                    let mut rng = self.people.rng.clone();
                    People::burst(p, &mut self.world, 0, (c.dir * 100.0, 200.0), &mut rng);
                    People::sever(p, &mut self.world, 1, (c.dir * 200.0, -100.0), &mut rng);
                    self.people.rng = rng;
                    p.alive = false;
                }
                self.world.damage(x + c.dir * 14.0, y + 2.0, 10.0, 600.0, (0.0, -200.0));
                self.cues.push(Cue::Burst { x: x + c.dir * 14.0, y });
                self.people.alarm(x, y, 500.0);
                self.hitstop = self.hitstop.max(0.12);
            }
            _ => {
                // A crater where the one underneath hit; whoever stands near is thrown.
                let y = self.floor_under(x, y);
                let broke = self.world.damage(x, y + 4.0, 30.0, 2600.0, (0.0, -500.0));
                self.world.damage(x, y + 14.0, 22.0, 2000.0, (0.0, -400.0));
                if broke > 0 {
                    self.bodies.check(x as i32 - 80, y as i32 - 80, x as i32 + 80, y as i32 + 80);
                }
                for side in [-1.0f32, 1.0] {
                    self.people.hit(&mut self.world, x + side * 34.0, y - 8.0, 40.0, 1200.0, (side * 700.0, -600.0));
                }
                self.people.alarm(x, y, 700.0);
                self.cues.push(Cue::Crash { x, y, big: true });
                self.hitstop = self.hitstop.max(0.2);
                let dir = c.dir;
                if c.you_on_top {
                    if let Some(r) = self.rival.as_mut() {
                        r.pool -= 46.0 * self.mods.slam;
                        r.mode = Mode::Stagger;
                        r.t = 0.0;
                        r.body.x = x + dir * 4.0;
                        r.body.y = y;
                        r.body.vx = dir * 120.0;
                        r.body.vy = -200.0;
                    }
                    self.player.vy = -260.0;
                    self.player.vx = -dir * 160.0;
                    self.rival_check_broken(dir);
                } else {
                    // It drove you into the ground.
                    self.player.take_damage(30.0);
                    self.player.vy = -200.0;
                    if let Some(r) = self.rival.as_mut() {
                        r.mode = Mode::Stalk;
                        r.t = 0.0;
                        r.cd = 1.5;
                        r.body.vy = -300.0;
                    }
                }
            }
        }
        self.clash_done = true;
    }

    fn rival_check_broken(&mut self, dir: f32) {
        let Some(r) = self.rival.as_mut() else { return };
        if r.pool <= 0.0 {
            if r.mode == Mode::Broken || r.pool < -20.0 {
                self.kill_rival(dir);
            } else {
                r.pool = 0.0;
                r.mode = Mode::Broken;
                r.t = 0.0;
                self.wanted.notes.push(format!("{} IS BROKEN", r.title()));
            }
        }
    }

    /// A prompt missed: it turns it round.
    fn clash_fail(&mut self, c: Clash) {
        self.player.carried = false;
        match c.kind {
            CKind::Finisher(id) => {
                if let Some(p) = self.people.list.iter_mut().find(|p| p.id == id) {
                    p.held = false;
                }
                self.player.vx = -c.dir * 300.0;
                self.wanted.notes.push("THEY TWIST FREE".into());
            }
            CKind::Pound => {
                // Slammed into the street from the sky.
                let mut c2 = c;
                c2.you_on_top = false;
                c2.phase = Phase::Dive;
                c2.prompt = None;
                c2.t = 0.0;
                self.player.carried = true;
                self.clash = Some(c2);
                return;
            }
            CKind::Piledriver => {
                let airborne = matches!(c.phase, Phase::Top);
                if let Some(r) = self.rival.as_mut() {
                    r.mode = Mode::Stalk;
                    r.t = 0.0;
                    r.cd = 1.0;
                }
                if airborne {
                    self.player.take_damage(18.0);
                    self.knock_you(c.dir * 200.0, 800.0);
                } else {
                    self.player.take_damage(14.0);
                    self.knock_you(-c.dir * 1100.0, -260.0);
                }
                self.wanted.notes.push("SHRUGGED OFF".into());
            }
        }
    }

    /// Put the two of you where the move has you.
    fn clash_place(&mut self, c: &Clash) {
        let (px, py) = (self.player.x, self.player.y);
        self.player.vx = 0.0;
        self.player.vy = 0.0;
        match c.kind {
            CKind::Finisher(id) => {
                if let Some(p) = self.people.list.iter_mut().find(|p| p.id == id) {
                    let overhead = !matches!(c.phase, Phase::Strike);
                    if overhead {
                        p.go_limp();
                        // Upside down over your head: head toward the ground in front.
                        let (cx, cy) = (px + c.dir * 8.0, py - H as f32 - 14.0);
                        let s = if c.phase == Phase::Spike { 1.0 } else { 0.0 };
                        let pins = [(CHEST, (cx, cy)), (HEAD, (cx + c.dir * (6.0 + 10.0 * s), cy + 14.0 + 24.0 * s)), (super::people::PELVIS, (cx - c.dir * 2.0, cy - 16.0))];
                        for (k, (tx, ty)) in pins {
                            let q = &mut p.pts[k];
                            q.x = tx;
                            q.y = ty;
                            q.px = tx;
                            q.py = ty;
                        }
                        p.asleep = false;
                    }
                }
            }
            _ => {
                let Some(r) = self.rival.as_mut() else { return };
                match c.phase {
                    Phase::Strike | Phase::Lift => {
                        r.body.x = px + c.dir * 20.0;
                        r.body.y = py;
                    }
                    Phase::Drive => {
                        r.body.x = px + c.dir * 22.0;
                        r.body.y = py;
                    }
                    _ => {
                        // Going up, the lifter holds the other overhead; coming
                        // down, whoever's on top drives the other in first.
                        let rival_above = match c.phase {
                            Phase::Dive => !c.you_on_top,
                            _ => c.kind == CKind::Piledriver,
                        };
                        r.body.x = px + c.dir * 4.0;
                        r.body.y = if rival_above { py - H as f32 + 6.0 } else { py + H as f32 * 0.8 };
                    }
                }
                r.body.vx = 0.0;
                r.body.vy = 0.0;
            }
        }
    }

    /// A building close ahead at chest height?
    fn wall_ahead(&self, dir: f32) -> bool {
        let (px, py) = self.player.chest();
        (20..80).step_by(4).any(|d| {
            let x = px + dir * d as f32;
            [py, py - 16.0].iter().all(|y| matches!(self.world.get(x as i32, *y as i32).kind(), super::material::Kind::Solid))
        })
    }
}
