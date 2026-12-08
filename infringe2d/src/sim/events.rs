//! Street events (the 3D game's EventDirector, ported): every so often,
//! somewhere off to the side, something happens without you. A mugging (stop
//! it and the handler notices), a brawl (likelier after dark), a gang
//! shootout with the police. People in an event have a `foe`; `feud`
//! drives them like thralls drive theirs. None of it is blamed on you.

use super::game::{Cue, Game};
use super::world::DT;
use super::people::{Role, State, CHEST, HEAD, R_HAND};
use super::rng::Rng;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Mugging,
    Brawl,
    Shootout,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Mugging => "mugging",
            Kind::Brawl => "brawl",
            Kind::Shootout => "shootout",
        }
    }
}

pub struct Event {
    pub kind: Kind,
    /// Everyone in it; for a mugging the first is the mugger, the second the victim.
    pub ids: Vec<u32>,
    pub x: f32,
    pub age: f32,
    /// Seconds with fewer than two still on their feet.
    pub lull: f32,
}

pub struct Director {
    pub enabled: bool,
    pub timer: f32,
    pub current: Option<Event>,
    /// Muggings stopped (you killed or downed the mugger with the victim alive).
    pub saved: u32,
    /// Events started (tests, the HUD).
    pub started: u32,
    rng: Rng,
}

/// How long an event may run.
const MAX_S: f32 = 45.0;

impl Director {
    pub fn new(seed: u64) -> Director {
        let mut rng = Rng::new(seed ^ 0xE7E7);
        let timer = rng.range(25.0, 50.0);
        Director { enabled: true, timer, current: None, saved: 0, started: 0, rng }
    }
}

impl Game {
    /// Start one now, off to the side of you (debug key, shots, tests).
    pub fn start_event(&mut self, kind: Kind) -> bool {
        if self.events.current.is_some() {
            self.end_event();
        }
        let ground = self.street.ground as f32 - 0.001;
        let w = self.street.land_end as f32;
        let side = if self.events.rng.coin() { 1.0 } else { -1.0 };
        let mut x = self.player.x + side * self.events.rng.range(260.0, 480.0);
        if x < 120.0 || x > w - 320.0 {
            x = self.player.x - side * self.events.rng.range(260.0, 480.0);
        }
        let x = x.clamp(120.0, w - 320.0);
        let mut ids = Vec::new();
        let spawn = |g: &mut Game, dx: f32, role: Role| {
            let id = g.people.spawn(x + dx, ground);
            if let Some(p) = g.people.list.iter_mut().find(|p| p.id == id) {
                p.dress(role);
            }
            id
        };
        match kind {
            Kind::Mugging => {
                let m = spawn(self, 0.0, Role::Gang);
                let v = spawn(self, 22.0, Role::Civilian);
                // A mugger with fists and a knife's worth of nerve, no gun.
                if let Some(p) = self.people.list.iter_mut().find(|p| p.id == m) {
                    p.armed = None;
                    p.foe = Some(v);
                }
                ids = vec![m, v];
            }
            Kind::Brawl => {
                let n = 2 + self.events.rng.below(3) as usize;
                for k in 0..n {
                    ids.push(spawn(self, k as f32 * 18.0, Role::Civilian));
                }
                // Square up in pairs (an odd one picks on the first).
                for k in 0..n {
                    let foe = ids[if k % 2 == 0 { (k + 1) % n } else { k - 1 }];
                    if let Some(p) = self.people.list.iter_mut().find(|p| p.id == ids[k]) {
                        p.foe = Some(foe);
                    }
                }
            }
            Kind::Shootout => {
                for k in 0..3 {
                    ids.push(spawn(self, k as f32 * 20.0, Role::Gang));
                }
                for k in 0..2 {
                    ids.push(spawn(self, 260.0 + k as f32 * 22.0, Role::Police));
                }
                for k in 0..5 {
                    let foe = if k < 3 { ids[3 + k % 2] } else { ids[k % 3] };
                    if let Some(p) = self.people.list.iter_mut().find(|p| p.id == ids[k]) {
                        p.foe = Some(foe);
                    }
                }
            }
        }
        self.events.started += 1;
        self.events.current = Some(Event { kind, ids, x, age: 0.0, lull: 0.0 });
        true
    }

    fn end_event(&mut self) {
        let Some(e) = self.events.current.take() else { return };
        for p in self.people.list.iter_mut() {
            if e.ids.contains(&p.id) {
                p.foe = None;
                p.aim_at = None;
                if p.role.fights() {
                    p.goal_x = None;
                }
            }
        }
        self.events.timer = self.events.rng.range(45.0, 90.0);
    }

    pub(crate) fn events_step(&mut self) {
        if self.events.current.is_none() {
            // Not while the street is at war with you, or a rival is here.
            if !self.events.enabled || self.wanted.stars >= 2 || self.rival.is_some() || self.clash.is_some() {
                return;
            }
            self.events.timer -= DT;
            if self.events.timer <= 0.0 {
                let night = self.sky.night();
                let r = self.events.rng.range(0.0, 1.0 + night * 1.5);
                let kind = if r < 0.4 {
                    Kind::Mugging
                } else if r < 0.7 {
                    Kind::Shootout
                } else {
                    Kind::Brawl
                };
                self.start_event(kind);
            }
            return;
        }
        let e = self.events.current.as_mut().unwrap();
        e.age += DT;
        let (kind, age) = (e.kind, e.age);
        let ids = e.ids.clone();
        // The police in it turn on you when you're wanted.
        if self.wanted.stars > 0 {
            for p in self.people.list.iter_mut() {
                if ids.contains(&p.id) && matches!(p.role, Role::Police) {
                    p.foe = None;
                }
            }
        }
        self.feud(&ids);
        let standing = |g: &Game, id: u32| g.people.get(id).map(|p| p.alive && p.state == State::Up).unwrap_or(false);
        let done = match kind {
            Kind::Mugging => {
                let (m, v) = (ids[0], ids[1]);
                let mugger_up = standing(self, m);
                let victim_alive = self.people.get(v).map(|p| p.alive).unwrap_or(false);
                // The victim cowers while it happens.
                if mugger_up {
                    if let Some(p) = self.people.list.iter_mut().find(|p| p.id == v) {
                        if p.state == State::Up && p.fleeing <= 0.0 {
                            p.crouch = (p.crouch + DT * 3.0).min(0.7);
                        }
                    }
                }
                if !mugger_up && victim_alive && self.people.get(m).map(|p| p.blamed).unwrap_or(false) {
                    self.events.saved += 1;
                    self.act("saved");
                    let c = self.wanted.corruption;
                    self.handler.react("save", c, 2.0, 1.0);
                    let (x, y) = self.people.get(v).map(|p| p.centre()).unwrap_or((0.0, 0.0));
                    self.cues.push(Cue::Saved { x, y });
                    true
                } else {
                    !mugger_up || !victim_alive
                }
            }
            _ => {
                let up = ids.iter().filter(|&&id| self.people.get(id).map(|p| p.foe.is_some() && p.alive && p.state == State::Up).unwrap_or(false)).count();
                let e = self.events.current.as_mut().unwrap();
                e.lull = if up < 2 { e.lull + DT } else { 0.0 };
                e.lull > 6.0
            }
        };
        // Too far behind you to matter, or gone on long enough.
        let far = (self.events.current.as_ref().unwrap().x - self.player.x).abs() > 1800.0;
        if done || age > MAX_S || far {
            self.end_event();
        }
    }

    /// Everyone with a foe goes for them: guns from range, fists up close.
    fn feud(&mut self, ids: &[u32]) {
        let tick = self.world.tick;
        let mut shots = Vec::new();
        let mut blows = Vec::new();
        for i in 0..self.people.list.len() {
            let p = &self.people.list[i];
            let Some(mut foe) = p.foe else { continue };
            if !p.alive || p.state != State::Up || p.held || p.thrall > 0.0 {
                continue;
            }
            // A downed foe: find another standing on the other side, or stop.
            let up = |id: u32| self.people.get(id).map(|q| q.alive && q.state == State::Up).unwrap_or(false);
            if !up(foe) {
                let mine = p.role;
                let next = ids.iter().copied().find(|&id| id != p.id && up(id) && self.people.get(id).map(|q| (q.role == Role::Gang) != (mine == Role::Gang) || mine == Role::Civilian).unwrap_or(false));
                match next {
                    Some(n) => foe = n,
                    None => {
                        // Nobody left standing: wait for them to get up.
                        let p = &mut self.people.list[i];
                        p.aim_at = None;
                        p.goal_x = None;
                        continue;
                    }
                }
            }
            let Some(j) = self.people.list.iter().position(|q| q.id == foe) else { continue };
            let (tx, ty) = self.people.list[j].centre();
            let th = self.people.list[j].pts[HEAD];
            let p = &mut self.people.list[i];
            p.foe = Some(foe);
            let id = p.id;
            if let Some(gun) = p.armed.as_ref() {
                let rifle = gun.rifle;
                let d = tx - p.x;
                p.goal_x = Some(if d.abs() > 220.0 { tx - d.signum() * 180.0 } else { p.x });
                p.aim_at = Some((th.x, th.y));
                // Crouched behind nothing much, popping off rounds at odd times.
                p.crouch = if (tick / 50 + id as u64) % 3 == 0 { 0.6 } else { 0.0 };
                if d.abs() < 300.0 && (tick + id as u64 * 17) % 37 == 0 {
                    let h = p.pts[R_HAND];
                    p.recoil = 1.0;
                    shots.push((id, (h.x, h.y), (th.x, th.y + 8.0), rifle));
                }
            } else {
                p.goal_x = Some(tx - (tx - p.x).signum() * 8.0);
                p.aim_at = None;
                if (tx - p.x).abs() < 16.0 && (ty - p.pts[CHEST].y).abs() < 30.0 && (tick + id as u64) % 32 == 0 {
                    let s = (tx - p.x).signum();
                    blows.push((tx + s * 2.0, th.y + 18.0, s, foe));
                }
            }
        }
        for (id, from, at, rifle) in shots {
            self.fire(id, from, at, 0.32, rifle, if rifle { 24.0 } else { 14.0 });
        }
        let old = self.people.blame;
        self.people.blame = false;
        for (x, y, s, foe) in blows {
            self.people.only = Some(foe);
            self.people.hit(&mut self.world, x, y, 7.0, 300.0, (s * 240.0, -90.0));
            self.people.only = None;
            self.cues.push(Cue::Hit { x, y, heavy: false });
        }
        self.people.blame = old;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::player::Input;

    fn quiet() -> Game {
        let mut g = Game::new(5, 2400, 800);
        g.vehicles.traffic = 0;
        g.vehicles.cars.clear();
        g.events.enabled = false;
        g.sky.hold = true;
        // Open street round the start, where the events happen.
        g.clear_lot(0, 1400);
        g
    }

    #[test]
    fn a_mugger_beats_the_victim_and_it_is_not_your_doing() {
        let mut g = quiet();
        g.start_event(Kind::Mugging);
        let e = g.events.current.as_ref().unwrap();
        let (m, v) = (e.ids[0], e.ids[1]);
        assert_eq!(g.people.get(m).unwrap().foe, Some(v));
        let hp0 = g.people.get(v).unwrap().blood;
        for _ in 0..60 * 8 {
            g.step(&Input::default());
        }
        let victim = g.people.get(v).unwrap();
        assert!(victim.blood < hp0 || victim.state != State::Up || !victim.alive, "the victim was beaten");
        assert!(!victim.blamed, "not on you");
        assert_eq!(g.wanted.stars, 0);
    }

    #[test]
    fn killing_the_mugger_saves_the_victim() {
        let mut g = quiet();
        g.start_event(Kind::Mugging);
        let e = g.events.current.as_ref().unwrap();
        let m = e.ids[0];
        for _ in 0..30 {
            g.step(&Input::default());
        }
        assert!(g.events.current.is_some(), "still going");
        // You put him down.
        let p = g.people.list.iter_mut().find(|p| p.id == m).unwrap();
        p.blamed = true;
        p.kill();
        for _ in 0..10 {
            g.step(&Input::default());
        }
        assert_eq!(g.events.saved, 1, "a save");
        assert!(g.events.current.is_none(), "and it's over");
    }

    #[test]
    fn a_shootout_is_fought_between_the_gang_and_the_police() {
        let mut g = quiet();
        g.start_event(Kind::Shootout);
        let ids = g.events.current.as_ref().unwrap().ids.clone();
        let mut shots = 0;
        for _ in 0..60 * 20 {
            g.step(&Input::default());
            shots += g.cues.iter().filter(|c| matches!(c, Cue::Shot { .. })).count();
        }
        assert!(shots > 6, "they exchange fire: {shots}");
        let hurt = ids.iter().filter(|&&id| g.people.get(id).map(|p| !p.alive || p.state != State::Up).unwrap_or(true)).count();
        assert!(hurt >= 1, "someone went down");
        assert_eq!(g.wanted.stars, 0, "none of it is on you: {:?}", g.wanted.notes);
    }

    #[test]
    fn events_start_on_their_own_and_brawls_come_after_dark() {
        let mut g = quiet();
        g.events.enabled = true;
        g.events.timer = 1.0;
        g.sky.hour = 23.0;
        let mut kinds = Vec::new();
        for _ in 0..60 * 600 {
            g.step(&Input::default());
            if let Some(e) = g.events.current.as_ref() {
                if kinds.last() != Some(&(e.kind, e.x as i32)) {
                    kinds.push((e.kind, e.x as i32));
                }
            }
        }
        assert!(kinds.len() >= 5, "several in ten minutes: {}", kinds.len());
        assert!(kinds.iter().any(|k| k.0 == Kind::Brawl), "a brawl at night");
    }
}
