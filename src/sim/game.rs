//! One running game: the world, you and the people, stepped together. The
//! player's blows land on the grid and on bodies; deaths and blows panic
//! whoever is near.

use super::bodies::Bodies;
use super::people::{Happened, People, State};
use super::player::{Event, Input, Player, H, W};
use super::rng::Rng;
use super::world::World;
use super::worldgen::{street, Street, Style, STOREY};

pub struct Game {
    pub world: World,
    pub street: Street,
    pub player: Player,
    pub people: People,
    pub bodies: Bodies,
    pub kills: u32,
}

impl Game {
    pub fn new(seed: u64, w: usize, h: usize) -> Game {
        let (world, street) = street(seed, w, h);
        let player = Player::new(street.start.0, street.start.1);
        let bodies = Bodies::new(&world, street.ground);
        let mut g = Game { world, street, player, people: People::new(seed), bodies, kills: 0 };
        g.populate(seed);
        g
    }

    fn populate(&mut self, seed: u64) {
        let mut rng = Rng::new(seed ^ 0x9E0E);
        let ground = self.street.ground as f32 - 0.001;
        // The pavement.
        let n = self.world.w / 160;
        for _ in 0..n {
            let x = rng.range(200.0, self.world.w as f32 - 40.0);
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

    pub fn step(&mut self, inp: &Input) {
        self.player.step(&mut self.world, inp);
        let events = std::mem::take(&mut self.player.events);
        let aim = self.player.aim;
        for e in &events {
            // Whatever broke may have cut something off.
            match *e {
                Event::Punch { x, y, broke, .. } | Event::Ram { x, y, broke } | Event::Slam { x, y, broke, .. } if broke > 0 => {
                    self.bodies.check(x as i32 - 60, y as i32 - 60, x as i32 + 60, y as i32 + 60);
                }
                _ => {}
            }
            match *e {
                Event::Punch { x, y, energy, .. } => {
                    let heavy = energy > 1000.0;
                    let r = if heavy { 20.0 } else { 11.0 };
                    let push = if heavy { 900.0 } else { 420.0 };
                    self.people.hit(&mut self.world, x, y, r, energy, (aim.0 * push, aim.1 * push - 60.0));
                    // A haymaker carries on through whoever is behind.
                    if heavy {
                        for (d, k) in [(22.0, 0.55), (44.0, 0.3)] {
                            self.people.hit(&mut self.world, x + aim.0 * d, y + aim.1 * d, r, energy * k, (aim.0 * push * k, aim.1 * push * k - 60.0));
                        }
                    }
                    self.people.alarm(x, y, if heavy { 420.0 } else { 220.0 });
                }
                Event::Ram { x, y, .. } => {
                    let v = (self.player.vx, self.player.vy);
                    self.people.hit(&mut self.world, x, y, 26.0, 900.0, (v.0 * 0.8, v.1 * 0.8 - 80.0));
                    self.people.alarm(x, y, 400.0);
                }
                Event::Slam { x, y, speed, .. } => {
                    let k = (speed / 900.0).clamp(0.4, 2.5);
                    let r = 30.0 + 40.0 * k;
                    for p in 0..2 {
                        let side = if p == 0 { -1.0 } else { 1.0 };
                        self.people.hit(&mut self.world, x + side * r * 0.35, y - 8.0, r * 0.7, 700.0 * k, (side * 500.0 * k, -500.0 * k));
                    }
                    self.people.alarm(x, y, 600.0);
                }
                Event::Fly(_) => {}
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
        self.people.step(&mut self.world, self.player.chest());
        self.bodies.step(&mut self.world);
        for c in self.bodies.crashes.clone() {
            self.people.hit(&mut self.world, c.x, c.y, c.radius * 1.2, c.energy * 1.5, (c.vx * 0.4, c.vy * 0.3 - 120.0));
            self.people.alarm(c.x, c.y, 500.0);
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
            if let Happened::Died { x, y, .. } = h {
                self.kills += 1;
                self.people.alarm(x, y, 500.0);
            }
        }
        self.world.step();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
