//! Powers beyond your fists (keys 1-0) and time bend (T), ported from the 3D
//! game. Each acts while LMB is held (RMB is a second verb for some), at the
//! cursor (`Input::aim` from the chest); each has a charge that fills while
//! used and locks the power when full until it has cooled.
//!
//! 1 strength (game.rs), 2 telekinesis, 3 the ship's beam, 4 heat vision,
//! 5 frost, 6 chain lightning, 7 pyro, 8 mind control, 9 radiation, 0 poison.
//! Their marks on people (chill, fire, char, doses, thralls, shock) are
//! stepped in `afflictions` every world tick, whatever power you hold.

use super::game::{Cue, Game};
use super::material::Mat;
use super::people::{People, Person, State, BONES, CHEST, HEAD, PELVIS, R_HAND};
use super::rng::Rng;
use super::world::DT;
use rapier2d::prelude::RigidBodyHandle;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Power {
    Strength,
    Telekinesis,
    Beam,
    Heat,
    Frost,
    Lightning,
    Pyro,
    Mind,
    Radiation,
    Poison,
}

impl Power {
    pub const ALL: [Power; 10] = [
        Power::Strength,
        Power::Telekinesis,
        Power::Beam,
        Power::Heat,
        Power::Frost,
        Power::Lightning,
        Power::Pyro,
        Power::Mind,
        Power::Radiation,
        Power::Poison,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Power::Strength => "STRENGTH",
            Power::Telekinesis => "TELEKINESIS",
            Power::Beam => "THE BEAM",
            Power::Heat => "HEAT VISION",
            Power::Frost => "FROST",
            Power::Lightning => "LIGHTNING",
            Power::Pyro => "PYRE",
            Power::Mind => "THRALL",
            Power::Radiation => "RADIANCE",
            Power::Poison => "MIASMA",
        }
    }
    /// The number key (1..9, then 0).
    pub fn key(self) -> u8 {
        let i = Power::ALL.iter().position(|p| *p == self).unwrap() as u8 + 1;
        i % 10
    }
    /// Charge used per second while firing (0 = free), and per use.
    fn drain(self) -> (f32, f32) {
        match self {
            Power::Strength => (0.0, 0.0),
            Power::Telekinesis => (0.1, 0.0),
            Power::Beam => (0.14, 0.0),
            Power::Heat => (0.24, 0.0),
            Power::Frost => (0.2, 0.0),
            Power::Lightning => (0.3, 0.0),
            Power::Pyro => (0.2, 0.0),
            Power::Mind => (0.0, 0.34),
            Power::Radiation => (0.22, 0.0),
            Power::Poison => (0.2, 0.0),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lifted {
    Person(u32),
    Piece(RigidBodyHandle),
}

pub struct Powers {
    pub current: Power,
    /// Charge used (0..1); full locks the power until it falls below `RELIGHT`.
    pub heat: f32,
    pub locked: bool,
    /// Time bend: on, and its own charge (1 = full).
    pub bend: bool,
    pub bend_charge: f32,
    /// Telekinesis: what's held and its offset from the cursor.
    pub tk: Vec<(Lifted, (f32, f32))>,
    /// The beam's column (x) while on, and what rides it.
    pub beam_x: Option<f32>,
    pub beam_load: Vec<Lifted>,
    /// Heat vision's ray this tick (from, to).
    pub ray: Option<((f32, f32), (f32, f32))>,
    /// Lightning: who's in the chain and the arcs drawn this tick.
    pub chain: Vec<u32>,
    pub arcs: Vec<Vec<(f32, f32)>>,
    /// A spray power is on (frost, pyre, radiance, miasma): its cone.
    pub spray: Option<((f32, f32), (f32, f32))>,
    pub cursor: (f32, f32),
    pub cursor_v: (f32, f32),
    /// Heat vision's damage building up per (person, bone).
    scorch: Vec<(u32, usize, f32)>,
    last_primary: bool,
    last_secondary: bool,
    last_bend: bool,
    pub firing: bool,
    pub rng: Rng,
    /// Free use of every power (the skill tree comes later; Port 6).
    pub open: [bool; 10],
}

pub const RELIGHT: f32 = 0.35;
const COOL: f32 = 0.3;
/// Time bend: how much faster you are than the world.
pub const BEND_K: u32 = 3;

impl Powers {
    pub fn new(seed: u64) -> Powers {
        Powers {
            current: Power::Strength,
            heat: 0.0,
            locked: false,
            bend: false,
            bend_charge: 1.0,
            tk: Vec::new(),
            beam_x: None,
            beam_load: Vec::new(),
            ray: None,
            chain: Vec::new(),
            arcs: Vec::new(),
            spray: None,
            cursor: (0.0, 0.0),
            cursor_v: (0.0, 0.0),
            scorch: Vec::new(),
            last_primary: false,
            last_secondary: false,
            last_bend: false,
            firing: false,
            rng: Rng::new(seed ^ 0x90E5),
            open: [true; 10],
        }
    }
}

fn norm(v: (f32, f32)) -> (f32, f32) {
    let l = (v.0 * v.0 + v.1 * v.1).sqrt();
    if l < 0.001 {
        (1.0, 0.0)
    } else {
        (v.0 / l, v.1 / l)
    }
}

/// Is (x, y) in the cone from `o` along `dir` (unit), `len` long, `half` radians wide?
fn in_cone(o: (f32, f32), dir: (f32, f32), len: f32, half: f32, x: f32, y: f32) -> bool {
    let (dx, dy) = (x - o.0, y - o.1);
    let along = dx * dir.0 + dy * dir.1;
    if along < 0.0 || along > len {
        return false;
    }
    let across = (dx * dir.1 - dy * dir.0).abs();
    across <= along * half.tan() + 6.0
}

fn bone_near(p: &Person, x: f32, y: f32, r: f32) -> Option<usize> {
    let mut best: Option<(usize, f32)> = None;
    for i in 0..BONES.len() {
        if p.gone[i] {
            continue;
        }
        let (a, b) = p.ends[i];
        let d = super::people::seg_dist(x, y, p.pts[a].x, p.pts[a].y, p.pts[b].x, p.pts[b].y);
        if d < r && best.map(|bb| d < bb.1).unwrap_or(true) {
            best = Some((i, d));
        }
    }
    best.map(|b| b.0)
}

impl Game {
    /// Where your eyes are (heat vision starts here).
    pub fn eye(&self) -> (f32, f32) {
        let (cx, cy) = self.player.chest();
        (cx + self.player.aim.0 * 2.0, cy - 13.0)
    }

    /// Select a power, toggle time bend, then act with the one in hand.
    pub(crate) fn power_step(&mut self, inp: &super::player::Input) {
        let pw = &mut self.powers;
        if inp.power > 0 {
            let want = Power::ALL[((inp.power as usize) + 9) % 10];
            if want != pw.current {
                let open = pw.open[(inp.power as usize + 9) % 10];
                if open {
                    self.release_power();
                    self.powers.current = want;
                    self.wanted.notes.push(want.name().into());
                } else {
                    self.wanted.notes.push(format!("{} IS SEALED", want.name()));
                }
            }
        }
        // Time bend: T toggles while there's charge.
        let pw = &mut self.powers;
        if inp.bend && !pw.last_bend && !self.bend_open {
            self.wanted.notes.push("TIME BEND IS SEALED".into());
        } else if inp.bend && !pw.last_bend {
            if pw.bend {
                pw.bend = false;
            } else if pw.bend_charge > 0.25 {
                pw.bend = true;
                self.cues.push(Cue::Bend);
            }
        }
        pw.last_bend = inp.bend;
        let (cx, cy) = self.player.chest();
        let cur = (cx + inp.aim.0, cy + inp.aim.1);
        let v = ((cur.0 - pw.cursor.0) / DT, (cur.1 - pw.cursor.1) / DT);
        pw.cursor_v = (pw.cursor_v.0 * 0.6 + v.0 * 0.4, pw.cursor_v.1 * 0.6 + v.1 * 0.4);
        pw.cursor = cur;
        let primary = inp.punch && !self.player.down;
        let pressed = primary && !pw.last_primary;
        let secondary = inp.grab && !pw.last_secondary;
        pw.last_primary = primary;
        pw.last_secondary = inp.grab;
        pw.ray = None;
        pw.arcs.clear();
        pw.spray = None;
        let power = pw.current;
        let (rate, per_use) = power.drain();
        // Charge: fills while firing, cools otherwise; full locks.
        let firing = primary && !pw.locked && power != Power::Strength;
        if firing {
            pw.heat = (pw.heat + rate * self.mods.drain * DT).min(1.0);
        } else {
            pw.heat = (pw.heat - COOL * DT).max(0.0);
        }
        if pw.heat >= 1.0 && !pw.locked {
            pw.locked = true;
            self.wanted.notes.push("SPENT".into());
        }
        if pw.locked && pw.heat < RELIGHT {
            pw.locked = false;
        }
        pw.firing = firing;
        if power == Power::Strength {
            return;
        }
        match power {
            Power::Telekinesis => self.telekinesis(primary && !self.powers.locked, pressed, secondary),
            Power::Beam => self.beam(firing),
            Power::Heat if firing => self.heat_vision(),
            Power::Frost if firing => self.frost(),
            Power::Lightning if firing => self.lightning(),
            Power::Pyro if firing => self.pyre(),
            Power::Mind if pressed && !self.powers.locked => {
                if self.thrall_at(cur) {
                    self.powers.heat = (self.powers.heat + per_use).min(1.0);
                }
            }
            Power::Radiation if firing => self.radiance(),
            Power::Poison if firing => self.miasma(),
            _ => {
                self.powers.chain.clear();
            }
        }
    }

    /// The world's tick for time bend's charge.
    pub(crate) fn bend_step(&mut self) {
        let pw = &mut self.powers;
        if pw.bend {
            pw.bend_charge -= 0.12 * DT * BEND_K as f32 * self.mods.bend;
            if pw.bend_charge <= 0.0 {
                pw.bend_charge = 0.0;
                pw.bend = false;
            }
        } else {
            pw.bend_charge = (pw.bend_charge + 0.05 * DT).min(1.0);
        }
    }

    /// Let go of whatever a power holds (switching powers, going down).
    pub(crate) fn release_power(&mut self) {
        let tk = std::mem::take(&mut self.powers.tk);
        let load = std::mem::take(&mut self.powers.beam_load);
        for (l, _) in tk.into_iter().map(|t| (t.0, ())).chain(load.into_iter().map(|l| (l, ()))) {
            match l {
                Lifted::Person(id) => {
                    if let Some(p) = self.people.list.iter_mut().find(|p| p.id == id) {
                        p.held = false;
                        p.thrown_t = 1.5;
                    }
                }
                Lifted::Piece(h) => {
                    if self.bodies.exists(h) {
                        self.bodies.set_held(h, false);
                    }
                }
            }
        }
        self.powers.beam_x = None;
        self.powers.chain.clear();
    }

    // --- 2: telekinesis ---------------------------------------------------

    fn telekinesis(&mut self, hold: bool, pressed: bool, squeeze: bool) {
        let cur = self.powers.cursor;
        if pressed && self.powers.tk.is_empty() {
            // Take hold of everyone and every loose piece near the cursor.
            let mut got = Vec::new();
            for p in self.people.list.iter_mut() {
                let (x, y) = p.centre();
                let d = ((x - cur.0).powi(2) + (y - cur.1).powi(2)).sqrt();
                if d < 46.0 * self.mods.tk && !p.held {
                    p.go_limp();
                    p.held = true;
                    p.blamed = true;
                    p.fleeing = 0.0;
                    got.push((Lifted::Person(p.id), ((x - cur.0) * 0.5, (y - cur.1) * 0.5)));
                }
            }
            for pc in &self.bodies.pieces {
                if pc.held {
                    continue;
                }
                if let Some((x, y)) = self.bodies.position(pc.h) {
                    let d = ((x - cur.0).powi(2) + (y - cur.1).powi(2)).sqrt();
                    if d < 50.0 + pc.size * 0.5 {
                        got.push((Lifted::Piece(pc.h), ((x - cur.0) * 0.4, (y - cur.1) * 0.4)));
                    }
                }
            }
            for (l, _) in &got {
                if let Lifted::Piece(h) = l {
                    self.bodies.set_held(*h, true);
                }
            }
            // Nothing loose: tear a lump out of the wall at the cursor.
            if got.is_empty() {
                if let Some(h) = self.bodies.rip(&mut self.world, cur.0, cur.1, 15.0) {
                    self.bodies.set_held(h, true);
                    got.push((Lifted::Piece(h), (0.0, 0.0)));
                    self.cues.push(Cue::Rip { x: cur.0, y: cur.1 });
                }
            }
            if !got.is_empty() {
                self.cues.push(Cue::Grab);
                self.people.alarm(cur.0, cur.1, 400.0);
            }
            self.powers.tk = got;
        }
        if self.powers.tk.is_empty() {
            return;
        }
        if hold {
            // Squeeze (RMB): pull the held apart.
            if squeeze {
                let ids: Vec<u32> = self.powers.tk.iter().filter_map(|(l, _)| if let Lifted::Person(id) = l { Some(*id) } else { None }).collect();
                let mut rng = self.people.rng.clone();
                for id in ids {
                    if let Some(p) = self.people.list.iter_mut().find(|p| p.id == id) {
                        for bi in [4usize, 6, 8, 10] {
                            if !p.cut[bi] && !p.gone[bi] {
                                let d = (rng.range(-1.0, 1.0), rng.range(-1.0, 1.0));
                                People::sever(p, &mut self.world, bi, (d.0 * 500.0, d.1 * 500.0), &mut rng);
                            }
                        }
                        People::burst(p, &mut self.world, 2, (0.0, -100.0), &mut rng);
                        p.alive = false;
                        p.blamed = true;
                        let (x, y) = p.centre();
                        self.cues.push(Cue::Burst { x, y });
                    }
                }
                self.people.rng = rng;
                self.hitstop = self.hitstop.max(0.08);
                self.powers.heat = (self.powers.heat + 0.25).min(1.0);
            }
            // Carry: spring each toward the cursor (+ its offset, shrinking).
            let tk = self.powers.tk.clone();
            let mut keep = Vec::new();
            for (l, off) in tk {
                let off = (off.0 * 0.97, off.1 * 0.97);
                let t = (cur.0 + off.0, cur.1 + off.1);
                match l {
                    Lifted::Person(id) => {
                        if let Some(p) = self.people.list.iter_mut().find(|p| p.id == id) {
                            let pin = if !p.gone[2] { CHEST } else { PELVIS };
                            let q = &mut p.pts[pin];
                            let (nx, ny) = (q.x + (t.0 - q.x) * 0.3, q.y + (t.1 - q.y) * 0.3);
                            q.px = q.x;
                            q.py = q.y;
                            q.x = nx;
                            q.y = ny;
                            p.asleep = false;
                            keep.push((l, off));
                        }
                    }
                    Lifted::Piece(h) => {
                        if let Some((x, y)) = self.bodies.position(h) {
                            let v = ((t.0 - x) * 10.0, (t.1 - y) * 10.0);
                            self.bodies.place(h, x + v.0 * DT, y + v.1 * DT, v.0, v.1);
                            keep.push((l, off));
                        }
                    }
                }
            }
            self.powers.tk = keep;
            return;
        }
        // Let go: fling along the cursor's swing.
        let v = self.powers.cursor_v;
        let sp = (v.0 * v.0 + v.1 * v.1).sqrt();
        let cap = 1400.0 * self.mods.tk;
        let k = if sp > cap { cap / sp } else { 1.0 } * 1.3;
        let v = (v.0 * k, v.1 * k);
        let flung = sp > 200.0;
        for (l, _) in std::mem::take(&mut self.powers.tk) {
            match l {
                Lifted::Person(id) => {
                    if let Some(p) = self.people.list.iter_mut().find(|p| p.id == id) {
                        p.held = false;
                        p.thrown_t = 2.5;
                        for q in p.pts.iter_mut() {
                            q.px = q.x - v.0 * DT;
                            q.py = q.y - v.1 * DT;
                        }
                    }
                }
                Lifted::Piece(h) => self.bodies.throw(h, v.0, v.1, v.0.signum() * 3.0),
            }
        }
        if flung {
            self.cues.push(Cue::Throw);
        }
    }

    // --- 3: the ship's beam ----------------------------------------------

    fn beam(&mut self, on: bool) {
        if !on {
            if self.powers.beam_x.is_some() {
                self.release_power();
            }
            return;
        }
        let cur = self.powers.cursor;
        let bx = match self.powers.beam_x {
            Some(x) => x + (cur.0 - x) * 0.12,
            None => cur.0,
        };
        self.powers.beam_x = Some(bx);
        let ground = self.street.ground as f32;
        let top = ground - 420.0;
        let t = self.world.tick as f32 * DT;
        // Take whoever stands in the column.
        let mut taken = Vec::new();
        for p in self.people.list.iter_mut() {
            let (x, y) = p.centre();
            if (x - bx).abs() < 20.0 && y > top && !p.held {
                p.go_limp();
                p.held = true;
                p.blamed = true;
                taken.push(Lifted::Person(p.id));
            }
        }
        if !taken.is_empty() {
            self.people.alarm(bx, ground, 500.0);
        }
        for pc in &self.bodies.pieces {
            if pc.held || pc.size > 40.0 {
                continue;
            }
            if let Some((x, _)) = self.bodies.position(pc.h) {
                if (x - bx).abs() < 22.0 {
                    taken.push(Lifted::Piece(pc.h));
                }
            }
        }
        for l in &taken {
            if let Lifted::Piece(h) = l {
                self.bodies.set_held(*h, true);
            }
        }
        self.powers.beam_load.extend(taken);
        // Lift them with a swirl; the ones at the top are taken aboard.
        let load = std::mem::take(&mut self.powers.beam_load);
        let mut keep = Vec::new();
        for l in load {
            match l {
                Lifted::Person(id) => {
                    let Some(p) = self.people.list.iter_mut().find(|p| p.id == id) else { continue };
                    let pin = if !p.gone[2] { CHEST } else { PELVIS };
                    let q = &mut p.pts[pin];
                    let sx = bx + ((t * 2.2 + id as f32).sin()) * 10.0;
                    let (nx, ny) = (q.x + (sx - q.x) * 0.1, q.y - 70.0 * DT);
                    q.px = q.x;
                    q.py = q.y;
                    q.x = nx;
                    q.y = ny;
                    p.asleep = false;
                    if ny < top {
                        // Aboard: a soul for the living, a specimen either way.
                        let was_alive = p.alive;
                        p.alive = false;
                        p.blamed = true;
                        p.bleeders.clear();
                        for g in p.gone.iter_mut() {
                            *g = true;
                        }
                        if was_alive {
                            let l = &p.look;
                            self.subjects.push(super::profile::Subject { skin: l.skin, hair: l.hair, top: l.top, legs: l.legs, bald: l.bald });
                            self.souls += 1 + self.mods.harvest_extra;
                            self.harvested += 1;
                            self.wanted.harvested();
                        }
                        self.specimens += 1;
                        let marked = self.assignment.as_ref().map(|a| a.marked.contains(&id)).unwrap_or(false);
                        if let Some(a) = self.assignment.as_mut() {
                            a.act("abduct");
                            if marked && was_alive {
                                a.act("specimen");
                            }
                        }
                        self.cues.push(Cue::Harvest { x: nx, y: ny });
                        for k in 0..20 {
                            let s = self.world.rand_shade();
                            self.world.spawn(nx, ny + k as f32, 0.0, -80.0, Mat::Soul, s);
                        }
                    } else {
                        keep.push(l);
                    }
                }
                Lifted::Piece(h) => {
                    let Some((x, y)) = self.bodies.position(h) else { continue };
                    if y < top {
                        // Swallowed by the ship: gone.
                        self.bodies.throw(h, 0.0, -400.0, 0.0);
                        continue;
                    }
                    let sx = bx + ((t * 1.7 + x).sin()) * 8.0;
                    self.bodies.place(h, x + (sx - x) * 0.1, y - 60.0 * DT, 0.0, -60.0);
                    keep.push(l);
                }
            }
        }
        self.powers.beam_load = keep;
    }

    // --- 4: heat vision --------------------------------------------------

    fn heat_vision(&mut self) {
        let from = self.eye();
        let cur = self.powers.cursor;
        let dir = norm((cur.0 - from.0, cur.1 - from.1));
        let (mut x, mut y) = (from.0 + dir.0 * 8.0, from.1 + dir.1 * 8.0);
        let tick = self.world.tick;
        let mut end = (from.0 + dir.0 * 520.0, from.1 + dir.1 * 520.0);
        'ray: for _ in 0..520 {
            x += dir.0;
            y += dir.1;
            // A rival: its armour takes it.
            if let Some(r) = &self.rival {
                if r.mode != super::rival::Mode::Dead && (x - r.body.x).abs() < 7.0 && y > r.body.y - super::player::H as f32 && y < r.body.y {
                    self.rival_take(2400.0 * DT, dir.0.signum());
                    end = (x, y);
                    break 'ray;
                }
            }
            // People first: the beam stops in whoever it crosses.
            for i in 0..self.people.list.len() {
                let (mx, my) = self.people.list[i].centre();
                if (mx - x).abs() > 40.0 || (my - y).abs() > 40.0 {
                    continue;
                }
                let Some(bi) = bone_near(&self.people.list[i], x, y, 3.0) else { continue };
                let id = self.people.list[i].id;
                let e = 1900.0 * DT;
                let total = match self.powers.scorch.iter_mut().find(|s| s.0 == id && s.1 == bi) {
                    Some(s) => {
                        s.2 += e;
                        s.2
                    }
                    None => {
                        self.powers.scorch.push((id, bi, e));
                        e
                    }
                };
                let p = &mut self.people.list[i];
                p.blamed = true;
                p.char_ = (p.char_ + 0.4 * DT).min(1.0);
                if p.alive && p.state == State::Up {
                    p.go_limp();
                }
                let part = BONES[bi].2;
                if total > part.sever_e() {
                    let mut rng = self.people.rng.clone();
                    if part.vital() {
                        People::burst(p, &mut self.world, bi, (dir.0 * 200.0, dir.1 * 200.0), &mut rng);
                        p.alive = false;
                        self.cues.push(Cue::Burst { x, y });
                    } else if bi > 2 {
                        People::sever(p, &mut self.world, bi, (dir.0 * 200.0, dir.1 * 200.0 - 80.0), &mut rng);
                        // Cauterised: the stump hardly bleeds.
                        for b in p.bleeders.iter_mut() {
                            b.rate *= 0.15;
                        }
                        self.cues.push(Cue::Sever { x, y });
                    }
                    self.people.rng = rng;
                    self.powers.scorch.retain(|s| !(s.0 == id && s.1 == bi));
                }
                if tick % 4 == 0 {
                    let s = self.world.rand_shade();
                    self.world.spawn(x, y, -dir.0 * 40.0, -60.0, Mat::Smoke, s);
                    self.people.alarm(x, y, 300.0);
                }
                end = (x, y);
                break 'ray;
            }
            if self.vehicles.cars.iter().any(|c| c.contains(x, y, 0.0)) || self.vehicles.heli.as_ref().map(|h| h.contains(x, y, 0.0)).unwrap_or(false) {
                if tick % 6 == 0 {
                    self.hit_vehicle(x, y, 3.0, 260.0, (0.0, 0.0));
                }
                end = (x, y);
                break;
            }
            let m = self.world.get(x as i32, y as i32);
            if !self.world.inside(x as i32, y as i32) {
                end = (x, y);
                break;
            }
            if matches!(m.kind(), super::material::Kind::Solid | super::material::Kind::Powder) && !matches!(m, Mat::Ice) {
                // Bore in: melt what it hits, set fire to what burns.
                if tick % 2 == 0 {
                    let broke = self.world.damage(x, y, 3.5, 260.0, (dir.0 * 60.0, dir.1 * 60.0));
                    if broke > 0 {
                        self.bodies.check(x as i32 - 20, y as i32 - 20, x as i32 + 20, y as i32 + 20);
                    }
                }
                if m.props().flammable > 0.0 && self.powers.rng.chance(0.2) {
                    self.world.ignite(x as i32, y as i32, 2);
                }
                if tick % 3 == 0 {
                    let s = self.world.rand_shade();
                    self.world.spawn(x - dir.0 * 2.0, y - dir.1 * 2.0, -dir.0 * 60.0 + self.powers.rng.range(-40.0, 40.0), -80.0, Mat::Fire, s);
                }
                end = (x, y);
                break;
            }
            if m == Mat::Ice {
                self.world.set(x as i32, y as i32, Mat::Water);
            } else if m == Mat::Water {
                // Flash water into dense rising steam.
                self.world.set_shade(x as i32, y as i32, Mat::Smoke, 222);
            } else if m == Mat::Toxin {
                // Ignite poison gas clouds on beam contact.
                self.world.ignite(x as i32, y as i32, 3);
            }
        }
        self.powers.ray = Some((from, end));
    }

    // --- 5: frost --------------------------------------------------------

    fn frost(&mut self) {
        let (o, dir) = self.spray_cone();
        let len = 200.0;
        let half = 0.32;
        self.powers.spray = Some((o, (o.0 + dir.0 * len, o.1 + dir.1 * len)));
        // Mist: snow that settles.
        for _ in 0..5 {
            let a = self.powers.rng.range(-half, half);
            let (s, c) = a.sin_cos();
            let d = (dir.0 * c - dir.1 * s, dir.0 * s + dir.1 * c);
            let sp = self.powers.rng.range(220.0, 420.0);
            let sh = self.world.rand_shade();
            self.world.spawn(o.0 + d.0 * 6.0, o.1 + d.1 * 6.0, d.0 * sp, d.1 * sp, Mat::IceShards, sh);
        }
        // Water freezes, fire goes out.
        for _ in 0..30 {
            let t = self.powers.rng.range(0.1, 1.0) * len;
            let a = self.powers.rng.range(-half, half);
            let (s, c) = a.sin_cos();
            let d = (dir.0 * c - dir.1 * s, dir.0 * s + dir.1 * c);
            let (x, y) = ((o.0 + d.0 * t) as i32, (o.1 + d.1 * t) as i32);
            match self.world.get(x, y) {
                Mat::Water | Mat::Blood => self.world.set(x, y, Mat::Ice),
                Mat::Fire => self.world.set(x, y, Mat::Air),
                _ => {}
            }
        }
        let mut freeze = Vec::new();
        for p in self.people.list.iter_mut() {
            let (x, y) = p.centre();
            if p.held || !in_cone(o, dir, len, half, x, y) {
                continue;
            }
            p.chill = (p.chill + 1.1 * DT).min(1.0);
            p.burning = 0.0;
            p.blamed = true;
            if p.alive && p.fleeing <= 0.0 && !p.role.fights() {
                p.fleeing = 4.0;
                p.flee_from = o.0;
            }
            if p.chill >= 1.0 {
                freeze.push(p.id);
            }
        }
        for id in freeze {
            self.statue(id);
        }
    }

    /// Freeze someone solid: their body becomes a rigid piece of ice that
    /// shatters when it lands hard (the grid's crash rules do the rest).
    pub fn statue(&mut self, id: u32) {
        let Some(i) = self.people.list.iter().position(|p| p.id == id) else { return };
        let p = &self.people.list[i];
        let mut cells: Vec<(i32, i32, Mat, u8)> = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for (bi, (_, _, part)) in BONES.iter().enumerate() {
            if p.gone[bi] {
                continue;
            }
            let (a, b) = p.ends[bi];
            let (pa, pb) = (p.pts[a], p.pts[b]);
            let r = part.radius() as f32 - if matches!(part, super::people::Part::Forearm | super::people::Part::Neck) { 0.5 } else { 0.0 };
            let shade = match part {
                super::people::Part::Head | super::people::Part::Neck | super::people::Part::Forearm => 150,
                super::people::Part::Torso | super::people::Part::Belly | super::people::Part::UpperArm => 122,
                _ => 104,
            };
            let n = ((pb.x - pa.x).abs().max((pb.y - pa.y).abs()) as i32).max(1);
            for k in 0..=n {
                let t = k as f32 / n as f32;
                let (x, y) = (pa.x + (pb.x - pa.x) * t, pa.y + (pb.y - pa.y) * t);
                let ri = r.ceil() as i32;
                for dy in -ri..=ri {
                    for dx in -ri..=ri {
                        if (dx * dx + dy * dy) as f32 > r * r + 0.5 {
                            continue;
                        }
                        let (cx, cy) = (x as i32 + dx, y as i32 + dy);
                        if self.world.get(cx, cy) != Mat::Air || !seen.insert((cx, cy)) {
                            continue;
                        }
                        cells.push((cx, cy, Mat::Ice, shade));
                    }
                }
            }
        }
        let v = {
            let q = p.pts[CHEST];
            ((q.x - q.px) / DT, (q.y - q.py) / DT)
        };
        let p = &mut self.people.list[i];
        p.alive = false;
        p.blamed = true;
        p.bleeders.clear();
        p.held = false;
        for g in p.gone.iter_mut() {
            *g = true;
        }
        let (x, y) = p.centre();
        if cells.len() > 8 {
            self.bodies.make_from_cells(&mut self.world, &cells, v.0 * 0.5, v.1 * 0.5, 0.0);
        }
        self.cues.push(Cue::Freeze { x, y });
        self.people.alarm(x, y, 400.0);
    }

    // --- 6: chain lightning ----------------------------------------------

    fn lightning(&mut self) {
        let cur = self.powers.cursor;
        let (cx, cy) = self.player.chest();
        let hand = (cx + self.player.aim.0 * 10.0, cy - 2.0 + self.player.aim.1 * 10.0);
        let tick = self.world.tick;
        if tick % 4 == 0 || self.powers.chain.is_empty() {
            // Pick: the living nearest the cursor, then the nearest next.
            let mut chain: Vec<u32> = Vec::new();
            let mut at = cur;
            let mut reach = 70.0;
            for _ in 0..6 {
                let mut best: Option<(u32, f32)> = None;
                for p in &self.people.list {
                    if !p.alive || chain.contains(&p.id) {
                        continue;
                    }
                    let (x, y) = p.centre();
                    let d = ((x - at.0).powi(2) + (y - at.1).powi(2)).sqrt();
                    if d < reach && best.map(|b| d < b.1).unwrap_or(true) {
                        best = Some((p.id, d));
                    }
                }
                let Some((id, _)) = best else { break };
                chain.push(id);
                at = self.people.get(id).map(|p| p.centre()).unwrap_or(at);
                reach = 110.0;
            }
            self.powers.chain = chain;
        }
        let mut pts = vec![hand];
        // A rival near the cursor draws the bolt first.
        if let Some(r) = &self.rival {
            let (rx, ry) = r.chest();
            if r.mode != super::rival::Mode::Dead && (rx - cur.0).abs() < 50.0 && (ry - cur.1).abs() < 50.0 {
                self.rival_take(1800.0 * DT, (rx - hand.0).signum());
                pts.push((rx, ry));
            }
        }
        let chain = self.powers.chain.clone();
        let mut rng = self.people.rng.clone();
        for id in &chain {
            let Some(p) = self.people.list.iter_mut().find(|p| p.id == *id) else { continue };
            p.shock = 0.25;
            p.blamed = true;
            p.blood -= 1.5 * DT;
            p.char_ = (p.char_ + 0.12 * DT).min(1.0);
            if p.alive && p.blood < 2.0 {
                p.kill();
            }
            // Jolts: the body jerks.
            if rng.chance(0.18) {
                p.go_limp();
                for q in p.pts.iter_mut() {
                    q.px -= rng.range(-0.5, 0.5);
                    q.py -= rng.range(-0.5, 0.25);
                }
            }
            pts.push(p.centre());
        }
        self.people.rng = rng;
        if chain.is_empty() && pts.len() == 1 {
            // Nobody: the bolt finds the nearest thing it hits.
            let dir = norm((cur.0 - hand.0, cur.1 - hand.1));
            let (mut x, mut y) = hand;
            for _ in 0..360 {
                x += dir.0;
                y += dir.1;
                if self.world.get(x as i32, y as i32).kind() == super::material::Kind::Solid || ((x - cur.0).abs() < 2.0 && (y - cur.1).abs() < 2.0) {
                    break;
                }
            }
            if self.vehicles.cars.iter().any(|c| c.contains(x, y, 4.0)) && tick % 6 == 0 {
                self.hit_vehicle(x, y, 6.0, 320.0, (0.0, 0.0));
            } else if tick % 10 == 0 {
                self.world.damage(x, y, 4.0, 160.0, (0.0, -40.0));
                if self.powers.rng.chance(0.4) {
                    self.world.ignite(x as i32, y as i32, 2);
                }
            }
            pts.push((x, y));
        } else if tick % 20 == 0 {
            let (x, y) = pts[1];
            self.people.alarm(x, y, 400.0);
        }
        // Jagged arcs between the points.
        for w in pts.windows(2) {
            let (a, b) = (w[0], w[1]);
            let n = 9;
            let mut arc = vec![a];
            let (nx, ny) = norm((-(b.1 - a.1), b.0 - a.0));
            for k in 1..n {
                let t = k as f32 / n as f32;
                let j = self.powers.rng.range(-7.0, 7.0);
                arc.push((a.0 + (b.0 - a.0) * t + nx * j, a.1 + (b.1 - a.1) * t + ny * j));
            }
            arc.push(b);
            self.powers.arcs.push(arc);
        }
        // Emergent conduction: if any arc endpoint touches Water or Blood, electrify everyone standing in the puddle.
        if let Some(&(ex, ey)) = pts.last() {
            let mut wet_hit = false;
            for dy in -4..=6 {
                for dx in -6..=6 {
                    if matches!(self.world.get(ex as i32 + dx, ey as i32 + dy), Mat::Water | Mat::Blood) {
                        wet_hit = true;
                        if tick % 6 == 0 && self.powers.rng.chance(0.25) {
                            self.world.set_shade(ex as i32 + dx, ey as i32 + dy, Mat::Smoke, 220);
                        }
                    }
                }
            }
            if wet_hit {
                for p in self.people.list.iter_mut() {
                    if !p.alive || (p.x - ex).abs() > 140.0 || (p.y - ey).abs() > 36.0 {
                        continue;
                    }
                    let standing_wet = (-4..=4).any(|dx| {
                        (-2..=3).any(|dy| matches!(self.world.get(p.x as i32 + dx, p.y as i32 + dy), Mat::Water | Mat::Blood))
                    });
                    if standing_wet {
                        p.shock = 0.3;
                        p.blamed = true;
                        p.blood -= 1.2 * DT;
                        if p.blood < 2.0 {
                            p.kill();
                        }
                    }
                }
            }
        }
        if tick % 5 == 0 {
            self.cues.push(Cue::Zap);
        }
    }

    /// Where sprays come from (the hand) and which way.
    fn spray_cone(&self) -> ((f32, f32), (f32, f32)) {
        let (cx, cy) = self.player.chest();
        let cur = self.powers.cursor;
        let dir = norm((cur.0 - cx, cur.1 - cy));
        ((cx + dir.0 * 8.0, cy - 2.0 + dir.1 * 8.0), dir)
    }

    // --- 7: pyre ---------------------------------------------------------

    fn pyre(&mut self) {
        let (o, dir) = self.spray_cone();
        let len = 150.0;
        let half = 0.26;
        self.powers.spray = Some((o, (o.0 + dir.0 * len, o.1 + dir.1 * len)));
        for _ in 0..7 {
            let a = self.powers.rng.range(-half, half);
            let (s, c) = a.sin_cos();
            let d = (dir.0 * c - dir.1 * s, dir.0 * s + dir.1 * c);
            let sp = self.powers.rng.range(200.0, 380.0);
            let sh = self.world.rand_shade();
            self.world.spawn(o.0 + d.0 * 4.0, o.1 + d.1 * 4.0, d.0 * sp, d.1 * sp, Mat::Fire, sh);
        }
        // Where the stream lands, it catches.
        let (mut x, mut y) = o;
        for _ in 0..len as i32 {
            x += dir.0;
            y += dir.1;
            if self.world.get(x as i32, y as i32).kind() == super::material::Kind::Solid {
                break;
            }
        }
        if self.world.tick % 3 == 0 {
            self.world.ignite(x as i32, y as i32, 4);
        }
        for _ in 0..3 {
            let t = self.powers.rng.range(0.3, 1.0) * len;
            let a = self.powers.rng.range(-half, half);
            let (s, c) = a.sin_cos();
            let d = (dir.0 * c - dir.1 * s, dir.0 * s + dir.1 * c);
            let (px, py) = ((o.0 + d.0 * t) as i32, (o.1 + d.1 * t) as i32);
            if self.world.get(px, py) == Mat::Air {
                self.world.set(px, py, Mat::Fire);
            }
        }
        for p in self.people.list.iter_mut() {
            let (cx, cy) = p.centre();
            if !p.held && in_cone(o, dir, len, half, cx, cy) {
                if p.burning <= 0.0 {
                    p.blamed = true;
                }
                p.burning = p.burning.max(8.0);
                p.chill = 0.0;
            }
        }
        if self.world.tick % 30 == 0 {
            self.people.alarm(x, y, 350.0);
            self.hit_vehicle(x, y, 8.0, 200.0, (0.0, 0.0));
        }
    }

    // --- 8: thrall -------------------------------------------------------

    fn thrall_at(&mut self, at: (f32, f32)) -> bool {
        // Canon rule (STORY.md): supes are immune to mind control — trying it provokes an immediate counter-clash.
        if let Some(r) = &self.rival {
            let (rx, ry) = r.chest();
            if r.mode != super::rival::Mode::Dead && (rx - at.0).abs() < 36.0 && (ry - at.1).abs() < 42.0 {
                self.wanted.notes.push("SUPES DO NOT BEND".into());
                self.handler.react("mind_immune", self.wanted.corruption, 8.0, 1.0);
                self.cues.push(Cue::Roar { x: rx, y: ry });
                let close = (rx - self.player.x).abs() < 85.0 && (ry - self.player.chest().1).abs() < 60.0;
                if close && self.open_sky(rx, ry) {
                    if let Some(rm) = self.rival.as_mut() {
                        rm.mode = super::rival::Mode::Held;
                        rm.t = 0.0;
                    }
                    self.begin_pound();
                } else {
                    self.force_attack(super::rival::Attack::Grab);
                    if let Some(rm) = self.rival.as_mut() {
                        rm.t = super::rival::tell_s(super::rival::Attack::Grab);
                    }
                }
                return true;
            }
        }
        let mut best: Option<(usize, f32)> = None;
        for (i, p) in self.people.list.iter().enumerate() {
            if !p.alive || p.held || p.thrall > 0.0 {
                continue;
            }
            for &k in &[HEAD, CHEST, PELVIS] {
                let q = p.pts[k];
                let d = ((q.x - at.0).powi(2) + (q.y - at.1).powi(2)).sqrt();
                if d < 26.0 && best.map(|b| d < b.1).unwrap_or(true) {
                    best = Some((i, d));
                }
            }
        }
        let Some((i, _)) = best else { return false };
        let p = &mut self.people.list[i];
        p.thrall = 25.0 * self.mods.thrall;
        p.fleeing = 0.0;
        p.calling = false;
        if p.walk_speed < 40.0 {
            p.walk_speed = 40.0;
        }
        let (x, y) = p.centre();
        self.cues.push(Cue::Thrall { x, y });
        self.wanted.notes.push(if p.role.fights() { "AN OFFICER TURNS".into() } else { "A THRALL".into() });
        true
    }

    /// Thralls hunt the nearest living soul that isn't one of yours.
    fn thralls_step(&mut self) {
        let tick = self.world.tick;
        let mut shots = Vec::new();
        let mut blows = Vec::new();
        for i in 0..self.people.list.len() {
            let p = &self.people.list[i];
            if p.thrall <= 0.0 {
                continue;
            }
            if !p.alive || p.state != State::Up || p.held {
                continue;
            }
            let (px, py) = (p.x, p.y);
            let mut best: Option<(usize, f32)> = None;
            for (j, q) in self.people.list.iter().enumerate() {
                if j == i || !q.alive || q.thrall > 0.0 || q.held {
                    continue;
                }
                let d = (q.x - px).abs() + (q.y - py).abs() * 2.0;
                if d < 500.0 && best.map(|b| d < b.1).unwrap_or(true) {
                    best = Some((j, d));
                }
            }
            let armed = p.armed.is_some();
            let p_id = p.id;
            let Some((j, _)) = best else {
                self.people.list[i].goal_x = None;
                self.people.list[i].aim_at = None;
                continue;
            };
            let (tx, ty) = self.people.list[j].centre();
            let th = self.people.list[j].pts[HEAD];
            let p = &mut self.people.list[i];
            if armed {
                let d = tx - p.x;
                p.goal_x = Some(if d.abs() > 150.0 { tx - d.signum() * 120.0 } else { p.x });
                p.aim_at = Some((th.x, th.y));
                if d.abs() < 260.0 && (tick + p_id as u64) % 24 == 0 {
                    let h = p.pts[R_HAND];
                    let rifle = p.armed.as_ref().map(|g| g.rifle).unwrap_or(false);
                    p.recoil = 1.0;
                    shots.push((p_id, (h.x, h.y), (th.x, th.y), rifle));
                }
            } else {
                p.goal_x = Some(tx - (tx - p.x).signum() * 8.0);
                p.aim_at = None;
                if (tx - p.x).abs() < 16.0 && (ty - p.pts[CHEST].y).abs() < 30.0 && (tick + p_id as u64) % 28 == 0 {
                    // The blow lands on them, not on the one throwing it.
                    let s = (tx - p.x).signum();
                    let ty2 = if self.people.list[j].state == State::Up { th.y + 6.0 } else { ty };
                    blows.push((tx + s * 2.0, ty2, s, self.people.list[j].id));
                }
            }
        }
        for (id, from, at, rifle) in shots {
            self.fire(id, from, at, 0.04, rifle, if rifle { 30.0 } else { 18.0 });
        }
        let old = self.people.blame;
        self.people.blame = true;
        for (x, y, s, target) in blows {
            self.people.only = Some(target);
            self.people.hit(&mut self.world, x, y, 7.0, 650.0, (s * 300.0, -120.0));
            self.people.only = None;
            self.cues.push(Cue::Hit { x, y, heavy: false });
        }
        self.people.blame = old;
    }

    // --- 9: radiance -----------------------------------------------------

    fn radiance(&mut self) {
        let (o, dir) = self.spray_cone();
        let len = 190.0;
        let half = 0.18;
        self.powers.spray = Some((o, (o.0 + dir.0 * len, o.1 + dir.1 * len)));
        for _ in 0..3 {
            let a = self.powers.rng.range(-half, half);
            let (s, c) = a.sin_cos();
            let d = (dir.0 * c - dir.1 * s, dir.0 * s + dir.1 * c);
            let sp = self.powers.rng.range(260.0, 460.0);
            let sh = self.world.rand_shade();
            self.world.spawn(o.0 + d.0 * 4.0, o.1 + d.1 * 4.0, d.0 * sp, d.1 * sp, Mat::Isotope, sh);
        }
        for p in self.people.list.iter_mut() {
            let (cx, cy) = p.centre();
            if in_cone(o, dir, len, half, cx, cy) {
                p.rad += 0.7 * DT * self.mods.dose;
                p.blamed = true;
            }
        }
    }

    // --- 0: miasma -------------------------------------------------------

    fn miasma(&mut self) {
        let (o, dir) = self.spray_cone();
        let len = 140.0;
        let half = 0.4;
        self.powers.spray = Some((o, (o.0 + dir.0 * len, o.1 + dir.1 * len)));
        for _ in 0..14 {
            let t = self.powers.rng.range(0.15, 1.0) * len;
            let a = self.powers.rng.range(-half, half);
            let (s, c) = a.sin_cos();
            let d = (dir.0 * c - dir.1 * s, dir.0 * s + dir.1 * c);
            let (x, y) = ((o.0 + d.0 * t) as i32, (o.1 + d.1 * t) as i32);
            if self.world.get(x, y) == Mat::Air {
                self.world.set(x, y, Mat::Toxin);
            }
        }
        for p in self.people.list.iter_mut() {
            let (cx, cy) = p.centre();
            if in_cone(o, dir, len, half, cx, cy) {
                p.blamed = true;
                p.poison += 0.5 * DT * self.mods.dose;
            }
        }
    }

    // --- marks on people, every world tick ------------------------------

    pub(crate) fn afflictions(&mut self) {
        self.thralls_step();
        let tick = self.world.tick;
        let mut rng = self.people.rng.clone();
        let mut spread: Vec<(f32, f32)> = Vec::new();
        for p in self.people.list.iter_mut() {
            p.shock = (p.shock - DT).max(0.0);
            p.chill = (p.chill - 0.15 * DT).max(0.0);
            if p.thrall > 0.0 {
                p.thrall -= DT;
                if p.thrall <= 0.0 || !p.alive {
                    p.thrall = 0.0;
                    p.goal_x = None;
                    p.aim_at = None;
                    if p.alive && !p.role.fights() {
                        p.fleeing = 4.0;
                    }
                }
            }
            if p.gone[0] && p.gone[2] {
                continue;
            }
            let (cx, cy) = p.centre();
            // Fire: they run blind, burn, char, and pass it on.
            if p.burning > 0.0 {
                p.burning -= DT;
                p.char_ = (p.char_ + 0.14 * DT).min(1.0);
                if p.alive {
                    p.blood -= 0.6 * DT;
                    if p.state == State::Up && !p.role.fights() && p.thrall <= 0.0 {
                        if p.fleeing <= 0.0 || rng.chance(0.02) {
                            p.fleeing = 2.0;
                            p.flee_from = p.x + rng.range(-20.0, 20.0);
                        }
                    }
                    if p.state == State::Up && p.blood < 3.2 && rng.chance(0.02) {
                        p.go_limp();
                    }
                }
                // Flames off the body.
                for _ in 0..2 {
                    let bi = rng.below(11) as usize;
                    if p.gone[bi] {
                        continue;
                    }
                    let q = p.pts[p.ends[bi].1];
                    let (fx, fy) = (q.x + rng.range(-3.0, 3.0), q.y + rng.range(-4.0, 1.0));
                    if w_air(&self.world, fx, fy) {
                        self.world.set(fx as i32, fy as i32, Mat::Fire);
                    }
                }
                if tick % 20 == (p.id as u64 % 20) {
                    spread.push((cx, cy));
                }
                // Water puts it out.
                if self.world.get(cx as i32, p.pts[PELVIS].y as i32) == Mat::Water {
                    p.burning = 0.0;
                }
            }
            // Radiation: sickness, retching, a slow death.
            let foot = p.pts[PELVIS];
            if tick % 10 == (p.id as u64 % 10) {
                let mut n = 0;
                for dy in (-6..=24).step_by(3) {
                    for dx in (-8..=8).step_by(2) {
                        if self.world.get(foot.x as i32 + dx, foot.y as i32 + dy) == Mat::Isotope {
                            n += 1;
                        }
                    }
                }
                p.rad += n as f32 * 0.004;
                // Miasma: breathing it.
                let h = p.pts[HEAD];
                let mut tox = 0;
                for (dx, dy) in [(0, 0), (-2, 0), (2, 0), (0, -2), (0, 2), (0, 4)] {
                    if self.world.get(h.x as i32 + dx, h.y as i32 + dy) == Mat::Toxin {
                        tox += 1;
                    }
                }
                if tox > 0 && p.alive {
                    p.poison += tox as f32 * 0.035;
                    if !p.role.fights() && p.fleeing <= 0.0 {
                        p.fleeing = 3.0;
                        p.flee_from = h.x + rng.range(-30.0, 30.0);
                    }
                }
            }
            if p.alive && p.rad > 0.5 {
                p.blood -= (p.rad - 0.5).min(2.0) * 0.18 * DT;
                if rng.chance(0.004 * p.rad.min(3.0)) {
                    let h = p.pts[HEAD];
                    for _ in 0..30 {
                        let s = self.world.rand_shade();
                        self.world.spawn(h.x + p.facing * 3.0, h.y + 3.0, p.facing * rng.range(40.0, 120.0), rng.range(-30.0, 30.0), Mat::Bile, s);
                    }
                    if p.state == State::Up && p.rad > 1.2 && rng.chance(0.4) {
                        p.go_limp();
                    }
                }
            }
            if p.alive && p.poison > 0.4 {
                p.blood -= (p.poison - 0.4).min(2.0) * 0.35 * DT;
                if p.state == State::Up && p.poison > 1.0 && rng.chance(0.03) {
                    // Choking: down, still breathing.
                    p.go_limp();
                }
                if rng.chance(0.01) {
                    let h = p.pts[HEAD];
                    self.world.blood_spray(h.x + p.facing * 2.0, h.y + 3.0, p.facing * 60.0, 10.0, 8, 40.0);
                }
            }
            // Writhing while it eats them.
            if p.alive && p.state == State::Limp && (p.burning > 0.0 || p.poison > 1.0 || p.shock > 0.0) && rng.chance(0.25) {
                for q in p.pts.iter_mut() {
                    q.px -= rng.range(-0.6, 0.6);
                    q.py -= rng.range(-0.5, 0.2);
                }
                p.asleep = false;
            }
            if p.alive && p.blood < 2.0 {
                p.kill();
            }
        }
        self.people.rng = rng;
        // Fire jumps to whoever is close.
        for (x, y) in spread {
            for p in self.people.list.iter_mut() {
                let (cx, cy) = p.centre();
                if p.burning <= 0.0 && (cx - x).abs() < 14.0 && (cy - y).abs() < 30.0 && p.chill < 0.3 {
                    p.burning = 5.0;
                    p.blamed = true;
                }
            }
        }
    }
}

fn w_air(w: &super::world::World, x: f32, y: f32) -> bool {
    w.get(x as i32, y as i32) == Mat::Air
}

#[cfg(test)]
mod tests {
    use super::super::game::Game;
    use super::super::player::{Input, Player};
    use super::*;

    fn field() -> Game {
        let mut g = Game::new(3, 2400, 800);
        g.people.list.clear();
        g.vehicles.cars.clear();
        g.vehicles.traffic = 0;
        // Open pavement: the start, cleared of buildings.
        g.clear_lot(0, 700);
        let (x, y) = g.street.start;
        g.player = Player::new(x, y);
        for _ in 0..10 {
            g.step(&Input::default());
        }
        g
    }

    fn victim(g: &mut Game, dx: f32) -> u32 {
        let (x, y) = (g.player.x + dx, g.player.y);
        let id = g.people.spawn(x, y);
        let p = g.people.list.iter_mut().find(|p| p.id == id).unwrap();
        p.walk_speed = 0.0;
        id
    }

    fn aim_at(g: &Game, id: u32) -> (f32, f32) {
        let (cx, cy) = g.player.chest();
        let (x, y) = g.people.get(id).unwrap().centre();
        (x - cx, y - cy)
    }

    fn hold(g: &mut Game, power: u8, id: u32, n: usize) {
        g.step(&Input { power, ..Default::default() });
        for _ in 0..n {
            let aim = g.people.get(id).map(|_| aim_at(g, id)).unwrap_or((60.0, 0.0));
            g.step(&Input { punch: true, aim, ..Default::default() });
        }
    }

    #[test]
    fn number_keys_pick_powers() {
        let mut g = field();
        g.step(&Input { power: 4, ..Default::default() });
        assert_eq!(g.powers.current, Power::Heat);
        g.step(&Input { power: 10, ..Default::default() });
        assert_eq!(g.powers.current, Power::Poison);
        assert_eq!(Power::Poison.key(), 0);
        g.step(&Input { power: 1, ..Default::default() });
        assert_eq!(g.powers.current, Power::Strength);
    }

    #[test]
    fn heat_vision_cuts_limbs_and_charges_up() {
        let mut g = field();
        let id = victim(&mut g, 80.0);
        hold(&mut g, 4, id, 150);
        let p = g.people.get(id);
        let cut = p.map(|p| p.cut.iter().chain(p.gone.iter()).filter(|c| **c).count()).unwrap_or(11);
        assert!(cut > 0, "something burned off");
        assert!(g.powers.heat > 0.3, "it charged up ({})", g.powers.heat);
    }

    #[test]
    fn frost_turns_someone_to_ice_that_falls() {
        let mut g = field();
        let id = victim(&mut g, 60.0);
        let pieces = g.bodies.pieces.len();
        hold(&mut g, 5, id, 120);
        assert!(g.people.get(id).is_none(), "they're gone from the living");
        assert!(g.bodies.pieces.len() > pieces || g.world.count(Mat::Ice) + g.world.count(Mat::IceShards) > 50, "an ice statue");
    }

    #[test]
    fn lightning_kills_in_a_chain() {
        let mut g = field();
        let a = victim(&mut g, 60.0);
        let b = victim(&mut g, 120.0);
        hold(&mut g, 6, a, 8);
        assert!(g.powers.chain.contains(&a) && g.powers.chain.contains(&b), "chain {:?}", g.powers.chain);
        for _ in 0..200 {
            g.step(&Input { punch: true, aim: (60.0, -4.0), ..Default::default() });
        }
        let dead = [a, b].iter().filter(|id| g.people.get(**id).map(|p| !p.alive).unwrap_or(true)).count();
        assert!(dead >= 1, "the current killed ({dead})");
    }

    #[test]
    fn telekinesis_lifts_and_flings() {
        let mut g = field();
        let id = victim(&mut g, 70.0);
        g.step(&Input { power: 2, ..Default::default() });
        let aim = aim_at(&g, id);
        g.step(&Input { punch: true, aim, ..Default::default() });
        assert!(g.people.get(id).unwrap().held, "lifted");
        // Raise it.
        for k in 0..40 {
            g.step(&Input { punch: true, aim: (aim.0, aim.1 - k as f32 * 3.0), ..Default::default() });
        }
        let y0 = g.street.ground as f32;
        assert!(g.people.get(id).unwrap().centre().1 < y0 - 80.0, "up in the air");
        // Swing and let go.
        for k in 0..6 {
            g.step(&Input { punch: true, aim: (aim.0 + k as f32 * 20.0, aim.1 - 120.0), ..Default::default() });
        }
        g.step(&Input { aim: (aim.0 + 140.0, aim.1 - 120.0), ..Default::default() });
        let p = g.people.get(id).unwrap();
        assert!(!p.held && p.thrown_t > 0.0, "flung");
    }

    #[test]
    fn the_beam_takes_them_aboard_for_a_soul() {
        let mut g = field();
        let id = victim(&mut g, 60.0);
        hold(&mut g, 3, id, 500);
        assert!(g.people.get(id).map(|p| !p.alive).unwrap_or(true), "taken");
        assert_eq!(g.souls, 1);
        assert_eq!(g.subjects.len(), 1, "a subject for the lab");
    }

    #[test]
    fn fire_spreads_and_burns_them_down() {
        let mut g = field();
        let id = victim(&mut g, 60.0);
        hold(&mut g, 7, id, 20);
        assert!(g.people.get(id).unwrap().burning > 0.0, "alight");
        for _ in 0..900 {
            g.step(&Input::default());
        }
        let p = g.people.get(id);
        assert!(p.map(|p| !p.alive).unwrap_or(true), "burned to death");
    }

    #[test]
    fn a_thrall_attacks_its_neighbour() {
        let mut g = field();
        let a = victim(&mut g, 50.0);
        let b = victim(&mut g, 110.0);
        g.step(&Input { power: 8, ..Default::default() });
        let aim = aim_at(&g, a);
        g.step(&Input { punch: true, aim, ..Default::default() });
        assert!(g.people.get(a).unwrap().thrall > 0.0);
        for _ in 0..600 {
            g.step(&Input::default());
        }
        let p = g.people.get(b);
        assert!(p.map(|p| !p.alive).unwrap_or(true), "the neighbour was beaten to death");
        assert_eq!(g.people.get(a).unwrap().state, State::Up, "the thrall still stands");
    }

    #[test]
    fn poison_and_radiation_kill_slowly() {
        let mut g = field();
        let a = victim(&mut g, 50.0);
        hold(&mut g, 10, a, 90);
        let mut g2 = field();
        let b = victim(&mut g2, 50.0);
        hold(&mut g2, 9, b, 120);
        for _ in 0..1800 {
            g.step(&Input::default());
            g2.step(&Input::default());
        }
        assert!(g.people.get(a).map(|p| !p.alive || p.poison > 0.5).unwrap_or(true), "poisoned");
        assert!(g2.people.get(b).map(|p| !p.alive || p.rad > 1.0).unwrap_or(true), "irradiated");
        assert!(g2.world.count(Mat::Isotope) > 20, "the ground glows");
    }

    #[test]
    fn time_bend_speeds_you_up_against_the_world() {
        let mut g = field();
        let x0 = g.player.x;
        g.step(&Input { bend: true, ..Default::default() });
        assert!(g.powers.bend);
        for _ in 0..12 {
            g.step(&Input { move_x: 1.0, ..Default::default() });
        }
        let bent = g.player.x - x0;
        let mut h = field();
        let x1 = h.player.x;
        for _ in 0..13 {
            h.step(&Input { move_x: 1.0, ..Default::default() });
        }
        let plain = h.player.x - x1;
        assert!(bent > plain * 2.2, "bent {bent} vs {plain}");
    }

    #[test]
    fn supe_is_immune_to_mind_control_and_counters() {
        let mut g = field();
        g.spawn_rival(Some(super::super::rival::RKind::Paragon));
        let (px, py) = (g.player.x, g.player.y);
        {
            let r = g.rival.as_mut().unwrap();
            r.body = Player::new(px + 60.0, py);
            r.cd = 99.0;
        }
        g.step(&Input { power: 8, ..Default::default() });
        let (cx, cy) = g.player.chest();
        let (rx, ry) = g.rival.as_ref().unwrap().chest();
        g.step(&Input { punch: true, aim: (rx - cx, ry - cy), ..Default::default() });
        assert!(g.wanted.notes.iter().any(|n| n == "SUPES DO NOT BEND"), "rejected mind control");
        assert!(g.clash.is_some() || matches!(g.rival.as_ref().unwrap().mode, super::super::rival::Mode::Strike(super::super::rival::Attack::Grab)), "started a counter-clash");
    }
}
