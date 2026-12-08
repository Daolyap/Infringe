//! Your human form (canon H, STORY.md) and what the street makes of you.
//!
//! You come down disguised: to everyone you're another pedestrian. Anything
//! no human could do (a punch, a power, a sprint, a leap, flight, lifting
//! something) drops the disguise. Once they can see you for what you are,
//! people climb a ladder: they stop and stare, then film you or back away,
//! and run if you come close or come at them. Put the disguise back on (H)
//! only where nobody is watching: the police then lose you in the crowd.
//!
//! Alarms (screams, crashes, explosions) reach only those who saw or heard
//! them: a line of sight to it, or close by. Damage nobody saw stays yours.

use super::game::{Cue, Game};
use super::people::{Act, Person, Role, State, HEAD};
use super::response::line_clear;
use super::world::DT;

/// How far people notice you, by day (cells; the sky's sight scales it).
pub const NOTICE_R: f32 = 360.0;
/// Closer than this, undisguised, and they run.
pub const SPOOK_R: f32 = 60.0;
/// The ladder: seconds of looking before they stare, then film or back off.
pub const STARE_S: f32 = 0.2;
pub const DECIDE_S: f32 = 1.6;
/// Cells of wreckage a witness watches you cause before they call it in.
pub const WRECK_CALL: f32 = 300.0;
/// The beam drops you where nobody stands this close.
pub const QUIET_R: f32 = 260.0;

impl Game {
    /// H: put the disguise on (only unwatched, on your feet) or drop it.
    pub fn toggle_disguise(&mut self) {
        if self.disguised {
            self.reveal();
            return;
        }
        if self.player.flying || !self.player.on_ground || self.held != super::game::Held::None {
            self.wanted.notes.push("LAND FIRST".into());
            return;
        }
        if self.watched() {
            self.wanted.notes.push("THEY'RE WATCHING: GET OUT OF SIGHT".into());
            return;
        }
        self.disguised = true;
        self.shimmer_t = 0.5;
        self.wanted.notes.push("DISGUISED".into());
        self.cues.push(Cue::Bend);
    }

    /// The disguise drops (by choice or because you did something no
    /// human could). Whoever is looking at you sees it happen.
    pub fn reveal(&mut self) {
        if !self.disguised {
            return;
        }
        self.disguised = false;
        self.shimmer_t = 0.5;
        self.wanted.notes.push("REVEALED".into());
        self.cues.push(Cue::Bend);
        let you = self.player.chest();
        let r = NOTICE_R * self.sky.sight_k();
        let w = &self.world;
        for p in self.people.list.iter_mut() {
            if Self::can_notice(p) && sees(w, p, you, r) {
                // Watching a person turn into that: straight to staring.
                p.noticed = p.noticed.max(STARE_S + 0.4);
            }
        }
    }

    /// Anyone standing who can see you now (civilians and officers alike).
    pub fn watched(&self) -> bool {
        let you = self.player.chest();
        let r = NOTICE_R * self.sky.sight_k();
        self.people.list.iter().any(|p| p.alive && p.state == State::Up && p.thrall <= 0.0 && !p.believer && sees(&self.world, p, you, r))
    }

    fn can_notice(p: &Person) -> bool {
        p.alive && p.state == State::Up && p.role == Role::Civilian && p.foe.is_none() && !p.believer && p.thrall <= 0.0 && !p.held
    }

    /// The reaction ladder, once a tick (each person looks every 6 ticks).
    pub(crate) fn notice_step(&mut self) {
        self.shimmer_t = (self.shimmer_t - DT).max(0.0);
        let pl = &self.player;
        let speed = if pl.on_ground { pl.vx.abs() } else { 0.0 };
        self.mask.mime(pl.x, pl.y, if pl.facing >= 0.0 { 1.0 } else { -1.0 }, speed);
        let you = self.player.chest();
        let (px, pvx) = (self.player.x, self.player.vx);
        let r = NOTICE_R * self.sky.sight_k();
        let disguised = self.disguised;
        let tick = self.world.tick;
        let film_k = (0.45 + self.people.film_k).min(0.9);
        let w = &self.world;
        for p in self.people.list.iter_mut() {
            if !Self::can_notice(p) || (tick + p.id as u64) % 6 != 0 {
                continue;
            }
            let dt = DT * 6.0;
            // Their own dice (no other system's random sequence moves).
            let roll = |salt: u32| super::rng::hash2(p.id as i32, (tick / 6) as i32, salt) as f32 / u32::MAX as f32;
            if disguised || p.fleeing > 0.0 || !sees(w, p, you, r) {
                p.noticed = (p.noticed - dt * 0.25).max(0.0);
                continue;
            }
            let d = (p.x - px).abs();
            // Nearer, they take it in faster.
            p.noticed += dt * (1.0 + (1.0 - d / r).max(0.0) * 2.0);
            let coming = (px - p.x).signum() != pvx.signum() && pvx.abs() > 120.0 && d < 200.0;
            if d < SPOOK_R || coming {
                // Too close, or coming at them: run.
                p.act = Act::Walk;
                p.wary = 0.0;
                p.fleeing = p.fleeing.max(6.0);
                p.flee_from = px;
                if !p.panicked {
                    p.panicked = true;
                    self.people.terrified += 1;
                }
                continue;
            }
            if p.noticed >= DECIDE_S {
                if matches!(p.act, Act::Stare) || (p.act == Act::Walk && p.wary <= 0.0) {
                    if d > 140.0 && roll(1) < film_k {
                        p.act = Act::Film;
                        p.act_t = 4.0 + roll(2) * 4.0;
                    } else {
                        p.act = Act::Walk;
                        p.wary = 4.0 + roll(3) * 3.0;
                        p.flee_from = px;
                    }
                }
                p.look_x = px;
            } else if p.noticed >= STARE_S && matches!(p.act, Act::Walk | Act::Phone | Act::Chat | Act::Queue) && p.wary <= 0.0 {
                p.act = Act::Stare;
                p.act_t = DECIDE_S + 0.3;
                p.look_x = px;
            }
        }
    }

    /// An alarm only those who saw it (a clear line to it) or heard it
    /// (close by) react to.
    pub fn alarm(&mut self, x: f32, y: f32, r: f32) {
        let w = &self.world;
        let hear = r * 0.3;
        self.people.alarm_some(x, y, r, &|p: &Person| {
            let h = p.pts[HEAD];
            ((h.x - x).powi(2) + (h.y - y).powi(2)).sqrt() < hear || line_clear(w, (h.x, h.y), (x, y - 8.0))
        });
    }

    /// Something broke by your hand: if a bystander saw it (and enough of
    /// it), they phone it in. Unseen damage stays anonymous.
    pub(crate) fn property_seen(&mut self, x: f32, y: f32, broke: usize) {
        let r = NOTICE_R * self.sky.sight_k();
        let w = &self.world;
        let witness = self
            .people
            .list
            .iter()
            .filter(|p| Self::can_notice(p) && !p.calling && sees(w, p, (x, y - 4.0), r))
            .min_by(|a, b| (a.x - x).abs().total_cmp(&(b.x - x).abs()))
            .map(|p| p.id);
        let Some(caller) = witness else { return };
        self.seen_damage += broke as f32;
        if self.seen_damage < WRECK_CALL {
            return;
        }
        self.seen_damage = 0.0;
        self.wanted.witness(caller, self.player.x, self.player.y);
        if let Some(p) = self.people.list.iter_mut().find(|p| p.id == caller) {
            if self.wanted.calls.iter().any(|c| c.caller == caller) {
                p.calling = true;
            }
        }
    }

    /// The beam drops you somewhere quiet: anyone standing near the start
    /// is moved along the pavement.
    pub(crate) fn quiet_start(&mut self) {
        let (sx, sy) = self.street.start;
        let end = self.street.land_end as f32;
        for p in self.people.list.iter_mut() {
            if p.role == Role::Civilian && (p.x - sx).abs() < QUIET_R && (p.y - sy).abs() < 30.0 {
                let side = if p.x >= sx { 1.0 } else { -1.0 };
                let mut nx = sx + side * (QUIET_R + 40.0 + (p.id % 7) as f32 * 30.0);
                if nx < 40.0 || nx > end - 40.0 {
                    nx = sx - side * (QUIET_R + 40.0 + (p.id % 7) as f32 * 30.0);
                }
                let dx = nx - p.x;
                p.x = nx;
                for q in p.pts.iter_mut() {
                    q.x += dx;
                    q.px += dx;
                }
            }
        }
    }
}

/// Can `p` see the point `at` (within `r`, nothing solid between)?
fn sees(w: &super::world::World, p: &Person, at: (f32, f32), r: f32) -> bool {
    let h = p.pts[HEAD];
    (h.x - at.0).abs() < r && (h.y - at.1).abs() < r * 0.6 && line_clear(w, (h.x, h.y), at)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::material::Mat;
    use crate::sim::player::{Input, Player};

    /// An open stretch with nobody about; you stand at x 700.
    fn quiet() -> Game {
        let mut g = Game::new(1, 3200, 900);
        g.people.list.clear();
        g.vehicles.traffic = 0;
        g.vehicles.cars.clear();
        g.events.enabled = false;
        g.sky.hold = true;
        g.set_hour(13.0);
        let gy = g.street.ground;
        for y in 0..gy {
            for x in 0..1600 {
                g.world.set(x, y, Mat::Air);
            }
        }
        g.player = Player::new(700.0, gy as f32 - 0.01);
        for _ in 0..10 {
            g.step(&Input::default());
        }
        g
    }

    fn still(g: &mut Game, x: f32) -> u32 {
        let id = g.people.spawn(x, g.street.ground as f32 - 0.01);
        let p = g.people.list.iter_mut().find(|p| p.id == id).unwrap();
        p.walk_speed = 0.0;
        id
    }

    fn run(g: &mut Game, n: usize, inp: Input) {
        for _ in 0..n {
            g.step(&inp);
        }
    }

    #[test]
    fn you_arrive_disguised_somewhere_quiet_and_walking_about_alarms_no_one() {
        for seed in [1u64, 2, 3, 4] {
            let mut g = Game::new(seed, 3200, 900);
            assert!(g.disguised, "you come down in your human form");
            let (sx, sy) = g.street.start;
            assert!(
                !g.people.list.iter().any(|p| p.role == Role::Civilian && (p.x - sx).abs() < QUIET_R && (p.y - sy).abs() < 30.0),
                "seed {seed}: nobody stands where the beam drops you"
            );
            for t in 0..600 {
                let dir = if (t / 200) % 2 == 0 { 1.0 } else { -1.0 };
                g.step(&Input { move_x: dir, jump: t % 90 == 0, aim: (dir, 0.0), ..Default::default() });
            }
            assert!(g.disguised, "walking and hopping keep the disguise");
            assert_eq!(g.people.terrified, 0, "seed {seed}: nobody panics at a pedestrian");
            assert!(!g.people.list.iter().any(|p| p.act == Act::Stare || p.noticed > 0.0), "seed {seed}: nobody stares");
            assert!(g.wanted.calls.is_empty() && g.wanted.stars == 0);
        }
    }

    #[test]
    fn showing_yourself_starts_the_ladder_stare_then_film_or_back_off_and_no_call() {
        let mut g = quiet();
        let ids: Vec<u32> = (0..6).map(|k| still(&mut g, 900.0 + k as f32 * 30.0)).collect();
        g.step(&Input { disguise: true, ..Default::default() });
        assert!(!g.disguised);
        run(&mut g, 30, Input::default());
        let staring = ids.iter().filter(|&&id| g.people.get(id).unwrap().act == Act::Stare).count();
        assert!(staring >= 5, "they stop and stare ({staring}/6)");
        assert_eq!(g.people.terrified, 0, "nobody runs from a figure standing still");
        run(&mut g, 120, Input::default());
        let (film, wary) = ids.iter().fold((0, 0), |(f, w), &id| {
            let p = g.people.get(id).unwrap();
            (f + (p.act == Act::Film) as i32, w + (p.wary > 0.0) as i32)
        });
        assert!(film + wary >= 5, "then they film you or back away (film {film}, wary {wary})");
        assert!(film >= 1 && wary >= 1, "a mix of both (film {film}, wary {wary})");
        assert!(g.wanted.calls.is_empty() && g.wanted.stars == 0, "being seen is not a crime");
    }

    #[test]
    fn come_at_them_undisguised_and_they_run() {
        let mut g = quiet();
        let id = still(&mut g, 900.0);
        g.step(&Input { disguise: true, ..Default::default() });
        run(&mut g, 60, Input::default());
        run(&mut g, 40, Input { move_x: 1.0, aim: (1.0, 0.0), ..Default::default() });
        let p = g.people.get(id).unwrap();
        assert!(p.fleeing > 0.0 || p.panicked, "they run when you close in");
    }

    #[test]
    fn a_punch_or_a_sprint_drops_the_disguise() {
        let mut g = quiet();
        run(&mut g, 3, Input { punch: true, aim: (1.0, 0.0), ..Default::default() });
        run(&mut g, 3, Input { aim: (1.0, 0.0), ..Default::default() });
        assert!(!g.disguised, "a punch");
        let mut g = quiet();
        run(&mut g, 60, Input { move_x: 1.0, boost: true, ..Default::default() });
        assert!(!g.disguised, "a sprint");
    }

    #[test]
    fn the_disguise_goes_back_on_only_out_of_sight() {
        let mut g = quiet();
        g.step(&Input { disguise: true, ..Default::default() });
        assert!(!g.disguised);
        g.step(&Input { disguise: true, ..Default::default() });
        assert!(g.disguised, "alone: back on");
        still(&mut g, 860.0);
        g.step(&Input { disguise: true, ..Default::default() });
        g.step(&Input { disguise: true, ..Default::default() });
        assert!(!g.disguised, "watched: it stays off");
        assert!(g.wanted.notes.iter().any(|n| n.starts_with("THEY'RE WATCHING")));
    }

    #[test]
    fn wreckage_someone_sees_is_called_in_unseen_wreckage_is_not() {
        // A wall between the witness and the wreck.
        for seen in [true, false] {
            let mut g = quiet();
            let gy = g.street.ground;
            if !seen {
                for y in gy - 120..gy {
                    for x in 860..880 {
                        g.world.set(x, y, Mat::Concrete);
                    }
                }
            }
            let w = still(&mut g, 1000.0);
            // Blows that broke cells in front of you (now open air).
            for _ in 0..8 {
                g.property_seen(740.0, gy as f32 - 30.0, 60);
            }
            assert_eq!(!g.wanted.calls.is_empty(), seen, "seen {seen}: a call only if they saw it");
            if seen {
                assert!(g.people.get(w).unwrap().calling, "the caller is visibly on the phone");
            }
        }
    }

    #[test]
    fn a_scream_reaches_only_those_who_see_or_hear_it() {
        let mut g = quiet();
        let gy = g.street.ground;
        for y in gy - 200..gy {
            for x in 1000..1030 {
                g.world.set(x, y, Mat::Concrete);
            }
        }
        let near = still(&mut g, 900.0);
        let behind = still(&mut g, 1250.0);
        g.alarm(800.0, gy as f32 - 30.0, 500.0);
        assert!(g.people.get(near).unwrap().panicked || g.people.get(near).unwrap().act == Act::Film, "in sight: they react");
        let b = g.people.get(behind).unwrap();
        assert!(!b.panicked && b.act != Act::Film, "behind a wall, far off: they never knew");
    }
}
