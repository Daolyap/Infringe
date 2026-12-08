//! Your lost peers (STORY.md: "Absorbing a lost peer's remains unlocks their
//! memories ... that's how the deeper story is told"). Each street hides the
//! remains of the next memory you haven't found: a shard of chitin on some
//! floor or roof, pulsing faintly. The visor feels it when you're near; hold
//! E on it to absorb it, and the memory plays.

use super::game::{Cue, Game};
use super::material::{Kind, Mat};
use super::rng::Rng;
use super::world::DT;

/// Hold E this long on the remains.
pub const ABSORB_S: f32 = 1.2;
/// Reach (cells) to absorb them.
pub const REACH: f32 = 34.0;
/// The visor feels them within this.
pub const SENSE_M: f32 = 700.0;
/// Seconds each line of a memory stays.
pub const LINE_S: f32 = 4.2;
/// Souls for each one recovered.
pub const SOULS: u32 = 4;

#[derive(Clone, Debug)]
pub struct Memory {
    pub id: String,
    pub peer: String,
    pub title: String,
    pub lines: Vec<String>,
}

pub fn all() -> Vec<Memory> {
    let v: serde_json::Value = serde_json::from_str(include_str!("../../data/memories.json")).expect("memories.json");
    v["memories"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|m| Memory {
                    id: m["id"].as_str().unwrap_or("").to_string(),
                    peer: m["peer"].as_str().unwrap_or("").to_string(),
                    title: m["title"].as_str().unwrap_or("").to_string(),
                    lines: m["lines"].as_array().map(|l| l.iter().filter_map(|s| s.as_str().map(String::from)).collect()).unwrap_or_default(),
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn get(id: &str) -> Option<Memory> {
    all().into_iter().find(|m| m.id == id)
}

/// The remains in this street.
#[derive(Clone, Debug)]
pub struct Relic {
    pub id: String,
    pub x: f32,
    pub y: f32,
    /// How long E has been held on it.
    pub hold: f32,
}

/// A memory playing on the visor.
#[derive(Clone, Debug)]
pub struct Playing {
    pub memory: Memory,
    pub age: f32,
}

impl Playing {
    pub fn done(&self) -> bool {
        self.age > 1.5 + self.memory.lines.len() as f32 * LINE_S + 1.0
    }
}

fn solid(m: Mat) -> bool {
    matches!(m.kind(), Kind::Solid | Kind::Powder)
}

impl Game {
    /// Hide the next memory you haven't found somewhere in the street:
    /// on a floor inside a building or on its roof, away from where you start.
    pub fn place_relic(&mut self, seed: u64) {
        self.relic = None;
        let Some(m) = all().into_iter().find(|m| !self.memories.contains(&m.id)) else { return };
        let mut rng = Rng::new(seed ^ 0x9E1C);
        let (sx, _) = self.street.start;
        let far: Vec<_> = self.street.buildings.iter().filter(|b| (b.x0 as f32 - sx).abs() > 500.0).cloned().collect();
        if far.is_empty() {
            return;
        }
        for _ in 0..40 {
            let b = &far[rng.below(far.len() as u32) as usize];
            let x = b.x0 + 24 + rng.below(((b.x1 - b.x0) - 48).max(1) as u32) as i32;
            // Every floor surface in this column, roof included.
            let mut spots = Vec::new();
            for y in (b.top - 40).max(1)..self.street.ground {
                if !solid(self.world.get(x, y)) && solid(self.world.get(x, y + 1)) && (1..14).all(|d| !solid(self.world.get(x, y - d))) {
                    spots.push(y);
                }
            }
            if spots.is_empty() {
                continue;
            }
            let y = spots[rng.below(spots.len() as u32) as usize];
            self.relic = Some(Relic { id: m.id.clone(), x: x as f32, y: y as f32, hold: 0.0 });
            return;
        }
    }

    /// Feel for it, hold E on it, play the memory.
    pub(crate) fn relic_step(&mut self, use_: bool) {
        if let Some(p) = self.memory.as_mut() {
            p.age += DT;
            if p.done() {
                self.memory = None;
            }
        }
        let (px, py) = self.player.chest();
        let Some(r) = self.relic.as_mut() else { return };
        // Knocked off its floor: it falls with the rubble.
        if !solid(self.world.get(r.x as i32, r.y as i32 + 1)) {
            r.y += 1.0;
            if r.y > self.world.h as f32 - 2.0 {
                r.y = self.world.h as f32 - 2.0;
            }
        }
        let near = (r.x - px).abs() < REACH && (r.y - py).abs() < REACH + 10.0;
        if !(use_ && near) {
            r.hold = 0.0;
            return;
        }
        r.hold += DT;
        if r.hold < ABSORB_S {
            return;
        }
        let r = self.relic.take().unwrap();
        self.memories.push(r.id.clone());
        self.souls += SOULS;
        for k in 0..50 {
            let s = self.world.rand_shade();
            let a = k as f32 * 0.5;
            self.world.spawn(r.x + a.cos() * 4.0, r.y - 3.0 + a.sin() * 4.0, (px - r.x) * 2.5 + a.cos() * 40.0, (py - r.y) * 2.5 - 60.0, Mat::Soul, s);
        }
        self.cues.push(Cue::Absorb { x: r.x, y: r.y });
        self.hitstop = self.hitstop.max(0.2);
        self.impact(0.4);
        if let Some(m) = get(&r.id) {
            self.memory = Some(Playing { memory: m, age: 0.0 });
        }
        self.act("relic");
        self.handler.react("relic", self.wanted.corruption, 0.0, 1.0);
    }

    /// 0..1: how strongly the visor feels the remains (0 when far or found).
    pub fn relic_sense(&self) -> Option<(f32, f32)> {
        let r = self.relic.as_ref()?;
        let d = ((r.x - self.player.x).powi(2) + (r.y - self.player.y).powi(2)).sqrt();
        (d < SENSE_M).then(|| (1.0 - d / SENSE_M, (r.x - self.player.x).signum()))
    }
}

#[cfg(test)]
mod tests {
    use super::super::game::Game;
    use super::super::player::{Input, Player};
    use super::*;

    #[test]
    fn memories_are_well_formed() {
        let all = all();
        assert!(all.len() >= 6);
        for m in &all {
            assert!(!m.id.is_empty() && !m.peer.is_empty() && !m.title.is_empty() && m.lines.len() >= 2, "{m:?}");
        }
    }

    #[test]
    fn remains_wait_in_a_building_and_absorbing_them_plays_the_memory() {
        let mut g = Game::new(7, 3200, 900);
        g.memories.clear();
        g.place_relic(7);
        let r = g.relic.clone().expect("hidden somewhere");
        assert_eq!(r.id, all()[0].id, "the first memory first");
        assert!(g.street.buildings.iter().any(|b| (b.x0..b.x1).contains(&(r.x as i32))), "inside a building's span");
        assert!(solid(g.world.get(r.x as i32, r.y as i32 + 1)), "resting on something");
        assert!(g.relic_sense().is_none() || (r.x - g.player.x).abs() < SENSE_M, "not felt from the start");
        // Walk up: the visor feels it.
        g.player = Player::new(r.x - 10.0, r.y);
        let souls = g.souls;
        assert!(g.relic_sense().map(|s| s.0 > 0.9).unwrap_or(false), "felt close by");
        // A tap does nothing; holding E takes it.
        g.step(&Input { use_: true, ..Default::default() });
        g.step(&Input::default());
        assert!(g.relic.is_some(), "a tap isn't enough");
        for _ in 0..((ABSORB_S / DT) as usize + 4) {
            g.step(&Input { use_: true, ..Default::default() });
        }
        assert!(g.relic.is_none(), "absorbed");
        assert_eq!(g.memories, vec![all()[0].id.clone()]);
        assert_eq!(g.souls, souls + SOULS);
        let p = g.memory.as_ref().expect("the memory plays");
        assert_eq!(p.memory.id, all()[0].id);
        // Next street: the next memory.
        let mut h = Game::new(8, 3200, 900);
        h.memories = g.memories.clone();
        h.place_relic(8);
        assert_eq!(h.relic.as_ref().unwrap().id, all()[1].id);
        // All found: nothing left to hide.
        h.memories = all().into_iter().map(|m| m.id).collect();
        h.place_relic(8);
        assert!(h.relic.is_none());
    }
}
