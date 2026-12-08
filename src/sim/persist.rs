//! The town keeps what you did to it. Peyleofshire is a handful of streets
//! you come back to in turn (`street_seed`); leaving one writes what changed
//! (cells against a fresh copy of the same street, the bodies still lying
//! there, broken mains, cleared lots, a cut railway) and coming back lays it
//! all down again. Fires have burnt out and the water has drained in the
//! meantime; the dead are still where they fell.

use super::game::Game;
use super::material::Mat;
use super::people::Corpse;
use serde::{Deserialize, Serialize};

/// Streets in the town: descents go round them in turn.
pub const STREETS: u64 = 5;
/// Bodies kept per street (the most recent).
pub const CORPSES_MAX: usize = 160;
/// Cells changed past which the street counts as ruined (handler, news).
pub const RUINED: usize = 60_000;
const MAGIC: &[u8; 4] = b"INF3";
/// The town's length in cells (25,600 = 1 km).
pub const TOWN_W: usize = 25_600;

/// Which street a session's descent lands on.
pub fn street_seed(session: u64) -> u64 {
    (session.max(1) - 1) % STREETS + 1
}

#[derive(Serialize, Deserialize, Default, Debug)]
struct Meta {
    w: usize,
    h: usize,
    corpses: Vec<Corpse>,
    /// Left edges of the buildings still standing in the street's list.
    buildings: Vec<i32>,
    /// Mains that went (index).
    mains: Vec<usize>,
    line_cut: bool,
    visits: u32,
    changed: usize,
}

/// What a return looks like (for the handler and tests).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Return {
    pub visits: u32,
    pub changed: usize,
    pub corpses: usize,
}

fn put(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn get(b: &[u8], at: &mut usize) -> Option<u32> {
    let s = b.get(*at..*at + 4)?;
    *at += 4;
    Some(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

impl Game {
    /// Everything that differs from street `seed` as generated, as bytes.
    pub fn snapshot(&self, seed: u64, visits: u32) -> Vec<u8> {
        let (fresh, _) = super::worldgen::street(seed, self.world.w, self.world.h);
        let w = &self.world;
        let n = w.mat.len();
        let differs = |i: usize| {
            let m = w.mat[i];
            // Flames and smoke don't outlast the visit.
            let m = if matches!(Mat::from_u8(m).kind(), super::material::Kind::Gas) { Mat::Air as u8 } else { m };
            m != fresh.mat[i] || w.stain[i] != fresh.stain[i] || w.bg[i] != fresh.bg[i] || (m != Mat::Air as u8 && w.shade[i] != fresh.shade[i])
        };
        let mut runs = Vec::new();
        let mut changed = 0usize;
        let mut i = 0;
        while i < n {
            if !differs(i) {
                i += 1;
                continue;
            }
            let s = i;
            while i < n && (differs(i) || (i + 1 < n && differs(i + 1))) {
                i += 1;
            }
            put(&mut runs, s as u32);
            put(&mut runs, (i - s) as u32);
            for k in s..i {
                let m = if matches!(Mat::from_u8(w.mat[k]).kind(), super::material::Kind::Gas) { Mat::Air as u8 } else { w.mat[k] };
                runs.extend_from_slice(&[m, w.shade[k], w.stain[k], w.bg[k], w.flags[k] & !super::world::F_BURN]);
            }
            changed += i - s;
        }
        let mut dead: Vec<&super::people::Person> = self.people.list.iter().filter(|p| !p.alive && !p.held).collect();
        dead.sort_by_key(|p| std::cmp::Reverse(p.id));
        let rails_ok = self.street.line.map(|l| rails_whole(&self.world, l)).unwrap_or(false);
        let meta = Meta {
            w: w.w,
            h: w.h,
            corpses: dead.iter().take(CORPSES_MAX).map(|p| p.corpse()).collect(),
            buildings: self.street.buildings.iter().map(|b| b.x0).collect(),
            mains: self.street.mains.iter().enumerate().filter(|(_, m)| m.burst.is_some()).map(|(i, _)| i).collect(),
            line_cut: self.street.line.is_some() && !rails_ok,
            visits,
            changed,
        };
        let js = serde_json::to_vec(&meta).unwrap_or_default();
        let mut out = MAGIC.to_vec();
        put(&mut out, js.len() as u32);
        out.extend_from_slice(&js);
        out.extend_from_slice(&runs);
        out
    }

    /// Lay an earlier visit back over this (freshly generated) street.
    pub fn restore(&mut self, b: &[u8]) -> Option<Return> {
        if b.get(0..4)? != MAGIC {
            return None;
        }
        let mut at = 4;
        let jl = get(b, &mut at)? as usize;
        let meta: Meta = serde_json::from_slice(b.get(at..at + jl)?).ok()?;
        at += jl;
        if meta.w != self.world.w || meta.h != self.world.h {
            return None;
        }
        let n = self.world.mat.len();
        while at < b.len() {
            let s = get(b, &mut at)? as usize;
            let len = get(b, &mut at)? as usize;
            let cells = b.get(at..at + len * 5)?;
            at += len * 5;
            if s + len > n {
                return None;
            }
            for k in 0..len {
                let c = &cells[k * 5..k * 5 + 5];
                let i = s + k;
                self.world.mat[i] = c[0];
                self.world.shade[i] = c[1];
                self.world.stain[i] = c[2];
                self.world.bg[i] = c[3];
                self.world.flags[i] = c[4];
                self.world.life[i] = 0;
            }
        }
        self.world.wake_all();
        // The street's furniture of events.
        let keep = &meta.buildings;
        self.street.buildings.retain(|b| keep.contains(&b.x0));
        for &i in &meta.mains {
            if let Some(m) = self.street.mains.get_mut(i) {
                // Long over: no flare, no fireball, the gush run dry.
                m.burst = Some(((m.x0 + m.x1) / 2, 1.0e6));
                m.run = (m.x1 - m.x0) * 2 + super::mains::STEP * 2;
            }
        }
        if meta.line_cut {
            self.street.line = None;
        }
        // The living don't stand inside what fell on the pavement.
        let w = &self.world;
        self.people.list.retain(|p| {
            !(p.alive && (8..40).step_by(8).any(|d| matches!(w.get(p.x as i32, p.y as i32 - d).kind(), super::material::Kind::Solid | super::material::Kind::Powder)))
        });
        for c in &meta.corpses {
            self.people.lay(c);
        }
        Some(Return { visits: meta.visits, changed: meta.changed, corpses: meta.corpses.len() })
    }

    /// Back on a street you've been to: the handler says how it looks.
    pub fn welcome_back(&mut self, r: Return) {
        let c = self.wanted.corruption;
        let line = if r.changed >= RUINED || r.corpses >= 25 { "return_ruined" } else if r.changed > 2_000 || r.corpses > 0 { "return_scarred" } else { "return" };
        self.handler.react(line, c, 0.0, 1.0);
    }
}

fn rails_whole(w: &super::world::World, l: super::worldgen::Line) -> bool {
    (l.x0 + 60..l.x1 - 60).all(|x| (l.rail_y - 8..l.rail_y + 4).any(|y| w.get(x, y) == Mat::Steel))
}

/// Where a street's file lives (next to the profile).
pub fn path(seed: u64) -> std::path::PathBuf {
    super::profile::path().with_file_name(format!("infringe_street_{seed}.bin"))
}

pub fn load(seed: u64) -> Option<Vec<u8>> {
    std::fs::read(path(seed)).ok()
}

pub fn save(seed: u64, bytes: &[u8]) {
    let _ = std::fs::write(path(seed), bytes);
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::player::{Input, Player};

    fn quiet(seed: u64) -> Game {
        let mut g = Game::new(seed, 2400, 900);
        g.vehicles.traffic = 0;
        g.vehicles.cars.clear();
        g
    }

    #[test]
    fn streets_come_round_in_turn() {
        let s: Vec<u64> = (1..=12).map(street_seed).collect();
        assert_eq!(&s[..6], &[1, 2, 3, 4, 5, 1]);
        assert!(s.iter().all(|&x| (1..=STREETS).contains(&x)));
    }

    #[test]
    fn an_untouched_street_saves_almost_nothing() {
        let g = quiet(2);
        let b = g.snapshot(2, 1);
        assert!(b.len() < 20_000, "{} bytes", b.len());
    }

    #[test]
    fn damage_stains_and_bodies_are_still_there_next_visit() {
        let mut g = quiet(2);
        let ground = g.street.ground;
        let b = g.street.buildings[1].clone();
        let (hx, hy) = ((b.x0 + b.x1) / 2, ground - 60);
        g.world.damage(hx as f32, hy as f32, 30.0, 9000.0, (0.0, 0.0));
        let area = |w: &super::super::world::World| -> Vec<Mat> { (hx - 40..hx + 40).flat_map(|x| (hy - 40..hy + 40).map(move |y| (x, y))).map(|(x, y)| w.get(x, y)).collect() };
        // A body in the street, and blood on the pavement.
        g.player = Player::new(b.x0 as f32 - 900.0, ground as f32 - 1.0);
        let id = g.people.spawn(b.x1 as f32 + 40.0, ground as f32 - 1.0);
        g.people.blame = false;
        let p = g.people.list.iter_mut().find(|p| p.id == id).unwrap();
        p.alive = false;
        p.state = super::super::people::State::Limp;
        for _ in 0..90 {
            g.step(&Input::default());
        }
        let stains: usize = g.world.stain.iter().filter(|&&s| s > 0).count();
        let dead_before = g.people.list.iter().filter(|p| !p.alive).count();
        assert!(dead_before >= 1);
        let bytes = g.snapshot(2, 1);

        let mut back = quiet(2);
        let hole = area(&g.world);
        assert_ne!(area(&back.world), hole, "a fresh street is whole");
        let r = back.restore(&bytes).expect("restores");
        assert_eq!(area(&back.world), hole, "the hole is still there");
        let stains2: usize = back.world.stain.iter().filter(|&&s| s > 0).count();
        assert_eq!(stains2, stains, "the stains too");
        assert_eq!(r.corpses, dead_before);
        assert!(back.people.list.iter().filter(|p| !p.alive).count() >= dead_before, "and the dead");
        // It runs on without falling over.
        for _ in 0..60 {
            back.step(&Input::default());
        }
    }

    #[test]
    fn a_broken_main_stays_broken_and_quiet() {
        let mut g = quiet(3);
        let m = g.street.mains[0].clone();
        g.player = Player::new(m.x0 as f32 - 900.0, g.street.ground as f32 - 1.0);
        g.world.damage(((m.x0 + m.x1) / 2) as f32, (m.y + 1) as f32, 5.0, 5000.0, (0.0, 0.0));
        for _ in 0..12 {
            g.step(&Input::default());
        }
        assert!(g.street.mains[0].burst.is_some());
        let bytes = g.snapshot(3, 1);
        let mut back = quiet(3);
        back.player = Player::new(m.x0 as f32 - 900.0, back.street.ground as f32 - 1.0);
        back.restore(&bytes).unwrap();
        let e = back.explosions;
        for _ in 0..240 {
            back.step(&Input::default());
        }
        assert_eq!(back.explosions, e, "it doesn't go off again");
    }

    #[test]
    fn a_wrong_or_damaged_file_is_ignored() {
        let mut g = quiet(2);
        assert!(g.restore(b"nope").is_none());
        let mut b = quiet(2).snapshot(2, 1);
        b.truncate(b.len().saturating_sub(3).max(10));
        let _ = g.restore(&b);
    }
}
