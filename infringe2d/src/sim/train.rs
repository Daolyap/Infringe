//! The elevated railway (worldgen builds the viaduct): every so often a
//! train comes out of one portal, crosses on the deck and goes into the
//! other. Break the rails ahead of it, ram it, throw a car at it or blow
//! something up beside it and it derails: the carriages leave the viaduct as
//! rigid wreckage and the passengers go with them.

use super::game::{Cue, Game};
use super::material::Mat;
use super::vehicles::VCell;
use super::world::DT;

/// A carriage's length and height (cells), the gap between them, how many.
pub const CAR_LEN: i32 = 170;
pub const CAR_H: i32 = 58;
pub const GAP: f32 = 8.0;
pub const CARRIAGES: usize = 3;
/// Cruising speed (cells/s) and the wait between trains.
pub const SPEED: f32 = 430.0;
pub const EVERY_S: f32 = 40.0;
/// Passengers thrown out of each derailed carriage.
pub const PASSENGERS: usize = 3;

#[derive(Clone)]
pub struct Train {
    /// The front's x, the way it runs (+1 right), speed.
    pub x: f32,
    pub dir: f32,
    pub speed: f32,
    pub cells: Vec<VCell>,
    /// Hit by something big this tick (explosions, thrown cars).
    pub struck: bool,
    pub hurt_t: f32,
    pub horned: bool,
}

impl Train {
    pub fn len() -> f32 {
        CARRIAGES as f32 * (CAR_LEN as f32 + GAP)
    }

    /// Carriage `i`'s bottom centre x.
    pub fn car_x(&self, i: usize) -> f32 {
        self.x - self.dir * (CAR_LEN as f32 * 0.5 + i as f32 * (CAR_LEN as f32 + GAP))
    }

    /// Does (x, y) fall within the train (rails at `rail_y`)?
    pub fn contains(&self, x: f32, y: f32, rail_y: f32, pad: f32) -> bool {
        let (a, b) = if self.dir > 0.0 { (self.x - Self::len(), self.x) } else { (self.x, self.x + Self::len()) };
        x > a - pad && x < b + pad && y > rail_y - CAR_H as f32 - pad && y < rail_y + pad
    }
}

/// One carriage facing right, bottom centre at (0, 0): a white body with a
/// teal band, a row of windows, doors, two bogies.
pub fn carriage() -> Vec<VCell> {
    let mut out = Vec::new();
    let half = CAR_LEN / 2;
    for x in -half..half {
        let round = (half - x.abs()).min(5);
        for y in 8..CAR_H - (5 - round).max(0) {
            let (m, shade) = if y >= 22 && y < 40 && (x + half) % 28 > 4 && x.abs() < half - 8 {
                (Mat::Glass, 120)
            } else if y >= 14 && y < 19 {
                (Mat::PaintGreen, 140)
            } else if (x + half) % 56 < 2 && y < 44 {
                (Mat::PaintBlack, 80)
            } else {
                (Mat::PaintWhite, 140 - (y % 4) as u8 * 3)
            };
            out.push(VCell { dx: x as i16, dy: -y as i16, mat: m, shade });
        }
    }
    for bx in [-half + 26, half - 26] {
        for dx in -14i32..=14 {
            for y in 0..8 {
                let wheel = y < 6 && ((dx + 7).abs() <= 4 || (dx - 7).abs() <= 4);
                out.push(VCell { dx: (bx + dx) as i16, dy: -y as i16, mat: if wheel { Mat::Rubber } else { Mat::Steel }, shade: 100 });
            }
        }
    }
    out
}

impl Game {
    pub(crate) fn train_step(&mut self) {
        let Some(line) = self.street.line else { return };
        let rail = line.rail_y as f32;
        if self.train.is_none() {
            self.train_t -= DT;
            if self.train_t <= 0.0 {
                self.train_t = EVERY_S * self.vehicles.rng.range(0.7, 1.3);
                let dir = if self.vehicles.rng.chance(0.5) { 1.0 } else { -1.0 };
                self.spawn_train(dir);
            }
            return;
        }
        let (px, py) = self.player.chest();
        let pspeed = (self.player.vx * self.player.vx + self.player.vy * self.player.vy).sqrt();
        let Some(t) = self.train.as_mut() else { return };
        t.hurt_t -= DT;
        let step = t.speed * DT;
        let nx = t.x + t.dir * step;
        // The rails ahead: anything missing under the front, on the deck, derails it.
        let mut cause = if t.struck { Some("STRUCK") } else { None };
        let (deck0, deck1) = (line.x0 as f32 + 60.0, line.x1 as f32 - 60.0);
        let mut x = t.x;
        while cause.is_none() && (x - nx).abs() >= 1.0 {
            x += t.dir;
            if x > deck0 && x < deck1 && self.world.get(x as i32, line.rail_y + 1) != Mat::Steel {
                cause = Some("THE RAILS WENT");
            }
        }
        t.x = nx;
        // You, in its way.
        if cause.is_none() && t.contains(px, py, rail, 6.0) {
            if pspeed > 300.0 {
                cause = Some("RAMMED");
            } else if t.hurt_t <= 0.0 {
                t.hurt_t = 0.6;
                let d = t.dir;
                self.player.take_damage(18.0);
                self.player.vx = d * 520.0;
                self.player.vy = -220.0;
                self.cues.push(Cue::Hurt);
                self.impact(0.5);
            }
        }
        let Some(t) = self.train.as_ref() else { return };
        // People on the line.
        let mut struck = Vec::new();
        for p in &self.people.list {
            let (cx, cy) = p.centre();
            if p.alive && t.contains(cx, cy, rail, 4.0) {
                struck.push((p.id, cx, cy));
            }
        }
        let (d, sp) = (t.dir, t.speed);
        for (id, cx, cy) in struck {
            self.people.only = Some(id);
            self.people.blame = false;
            self.people.hit(&mut self.world, cx, cy, 16.0, 3500.0, (d * sp * 1.2, -150.0));
            self.people.blame = true;
            self.people.only = None;
        }
        // The horn as it comes out near you.
        if let Some(t) = self.train.as_mut() {
            if !t.horned && (t.x - px).abs() < 700.0 {
                t.horned = true;
                self.cues.push(Cue::Horn { x: t.x, y: rail - 30.0 });
            }
        }
        if let Some(why) = cause {
            self.derail(why);
            return;
        }
        // Gone into the far portal.
        let t = self.train.as_ref().unwrap();
        let tail = t.x - t.dir * Train::len();
        if (t.dir > 0.0 && tail > line.x1 as f32) || (t.dir < 0.0 && tail < line.x0 as f32) {
            self.train = None;
        }
    }

    pub fn spawn_train(&mut self, dir: f32) {
        let Some(line) = self.street.line else { return };
        let mut cells = carriage();
        if dir < 0.0 {
            for c in cells.iter_mut() {
                c.dx = -c.dx;
            }
        }
        let x = if dir > 0.0 { line.x0 as f32 } else { line.x1 as f32 };
        self.train = Some(Train { x, dir, speed: SPEED, cells, struck: false, hurt_t: 0.0, horned: false });
    }

    /// Off the rails: every carriage leaves the deck as wreckage, its
    /// passengers thrown out with it.
    pub fn derail(&mut self, why: &str) {
        let Some(line) = self.street.line else { return };
        let Some(t) = self.train.take() else { return };
        let rail = line.rail_y;
        let (deck0, deck1) = (line.x0 as f32 + 60.0, line.x1 as f32 - 60.0);
        // The span gives way under the whole train: the carriages go down to the street.
        let tail = t.x - t.dir * Train::len();
        let (a, b) = (t.x.min(tail).max(deck0) - 30.0, t.x.max(tail).min(deck1) + 50.0);
        // (Cleared outright, its rubble thrown down: rubble left in place
        // would hold the carriages up while it trickled away.)
        let deck = rail + 7;
        for x in a as i32..b as i32 {
            for y in rail - 1..deck + 12 {
                let m = self.world.get(x, y);
                if m == Mat::Air {
                    continue;
                }
                self.world.set(x, y, Mat::Air);
                if (x + y) % 4 == 0 {
                    let s = self.world.rand_shade();
                    let rng = &mut self.vehicles.rng;
                    self.world.spawn(x as f32, y as f32, t.dir * rng.range(40.0, 200.0), rng.range(60.0, 260.0), Mat::ConcreteRubble, s);
                }
            }
        }
        // And the piers under it, crumbling to the street.
        let ground = self.street.ground;
        for x in a as i32..b as i32 {
            for y in deck + 12..ground {
                if self.world.get(x, y) == Mat::Brick {
                    self.world.set(x, y, Mat::Air);
                    if (x * 7 + y) % 9 == 0 {
                        let s = self.world.rand_shade();
                        let rng = &mut self.vehicles.rng;
                        self.world.spawn(x as f32, y as f32, rng.range(-60.0, 60.0), rng.range(0.0, 120.0), Mat::BrickRubble, s);
                    }
                }
            }
        }
        self.bodies.check(a as i32 - 60, rail - 40, b as i32 + 60, ground);
        for i in 0..CARRIAGES {
            let cx = t.car_x(i);
            // Still inside a portal: it stays in the tunnel.
            if cx < deck0 || cx > deck1 {
                continue;
            }
            let k = 1.0 - i as f32 * 0.15;
            let rng = &mut self.vehicles.rng;
            // The front noses down into the gap; the rest jackknife after it.
            let (vx, vy, spin) = (t.dir * t.speed * 0.45 * k, rng.range(-60.0, 40.0), t.dir * rng.range(0.4, 1.6) * if i % 2 == 0 { 1.0 } else { -1.0 });
            let cells: Vec<(i32, i32, Mat, u8)> = t.cells.iter().map(|v| (cx as i32 + v.dx as i32, rail - 1 + v.dy as i32, v.mat, v.shade)).collect();
            if let Some(h) = self.bodies.make_from_cells(&mut self.world, &cells, vx, vy, spin) {
                if i == 0 {
                    self.vehicles.wrecks.push(super::vehicles::Wreck { h, x: cx, y: rail as f32 - 30.0, burn: 5.0, police: false, paint: Mat::PaintWhite });
                }
            }
            for p in 0..PASSENGERS {
                // Thrown out through the windows, clear of the wreck.
                let id = self.people.spawn(cx - 50.0 + p as f32 * 50.0, (rail - CAR_H - 6) as f32);
                if let Some(q) = self.people.list.iter_mut().find(|q| q.id == id) {
                    q.go_limp();
                    q.thrown_t = 2.0;
                    q.blamed = true;
                    let (pvx, pvy) = (vx * 1.1 + (p as f32 - 1.0) * 80.0, vy - 80.0);
                    for pt in q.pts.iter_mut() {
                        pt.px = pt.x - pvx * DT;
                        pt.py = pt.y - pvy * DT;
                    }
                }
            }
        }
        self.derails += 1;
        self.wanted.notes.push(format!("DERAILED: {why}"));
        self.cues.push(Cue::Explosion { x: t.x, y: rail as f32 - 30.0 });
        self.impact(1.0);
        self.hitstop = self.hitstop.max(0.12);
        self.people.alarm(t.x, rail as f32, 900.0);
        self.act("derail");
        self.handler.react("derail", self.wanted.corruption, 0.0, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::super::game::Game;
    use super::super::player::{Input, Player};
    use super::*;

    fn with_line() -> Game {
        for seed in 1..30 {
            let g = Game::new(seed, 3200, 900);
            if g.street.line.is_some() {
                return g;
            }
        }
        panic!("no street with a railway");
    }

    #[test]
    fn most_long_streets_have_a_railway() {
        let n = (1..21).filter(|s| Game::new(*s, 3200, 900).street.line.is_some()).count();
        assert!(n >= 12, "{n}/20 streets have one");
    }

    #[test]
    fn trains_cross_and_derail_where_the_rails_are_cut() {
        let mut g = with_line();
        g.vehicles.traffic = 0;
        g.vehicles.cars.clear();
        let line = g.street.line.unwrap();
        g.player = Player::new(line.x0 as f32 - 300.0, g.street.ground as f32 - 1.0);
        // An intact line: it crosses and is gone.
        g.spawn_train(1.0);
        let mut gone = false;
        for _ in 0..((line.x1 - line.x0) as f32 / SPEED / DT) as usize + 120 {
            g.step(&Input::default());
            if g.train.is_none() {
                gone = true;
                break;
            }
        }
        assert!(gone && g.derails == 0, "crossed cleanly");
        // Cut the rails mid-span.
        let mid = (line.x0 + line.x1) / 2;
        g.world.damage(mid as f32, (line.rail_y + 2) as f32, 8.0, 9000.0, (0.0, -100.0));
        let people = g.people.list.len();
        g.spawn_train(1.0);
        for _ in 0..300 {
            g.step(&Input::default());
            if g.derails > 0 {
                break;
            }
        }
        assert_eq!(g.derails, 1, "off the rails");
        assert!(g.train.is_none());
        assert!(g.people.list.len() >= people + PASSENGERS, "passengers thrown out");
        assert!(!g.bodies.pieces.is_empty(), "carriages as wreckage");
    }

    #[test]
    fn an_explosion_beside_it_derails_it() {
        let mut g = with_line();
        g.vehicles.traffic = 0;
        g.vehicles.cars.clear();
        let line = g.street.line.unwrap();
        g.player = Player::new(line.x0 as f32 - 300.0, g.street.ground as f32 - 1.0);
        g.spawn_train(1.0);
        for _ in 0..40 {
            g.step(&Input::default());
        }
        let x = g.train.as_ref().unwrap().x - 100.0;
        g.explode(x, (line.rail_y + 30) as f32);
        g.step(&Input::default());
        assert_eq!(g.derails, 1);
    }
}
