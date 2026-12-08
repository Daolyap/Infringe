//! Set pieces under the street: gas and water mains (worldgen lays them under
//! the pavement where there's no basement). Break a gas main and it flares
//! for a second, then goes up along its whole length, a fireball racing both
//! ways down the street. Break a water main and it gushes for half a minute,
//! flooding whatever is open below (basements, craters).

use super::game::Game;
use super::material::Mat;
use super::worldgen::Utility;
use super::world::DT;

/// Seconds a gas main flares before it goes.
pub const FUSE_S: f32 = 1.0;
/// The fireball's step along the pipe (cells) and how often it steps.
pub const STEP: i32 = 52;
pub const STEP_S: f32 = 0.08;
/// Seconds a water main gushes.
pub const GUSH_S: f32 = 30.0;

impl Game {
    pub(crate) fn mains_step(&mut self) {
        let ground = self.street.ground;
        let scan = self.world.tick % 6 == 0;
        let mut booms: Vec<(f32, f32)> = Vec::new();
        let mut gush: Vec<(i32, i32, f32)> = Vec::new();
        let mut flare: Vec<(i32, i32)> = Vec::new();
        let mut broke: Vec<Utility> = Vec::new();
        let mut burn_out: Vec<(i32, i32, i32)> = Vec::new();
        for m in self.street.mains.iter_mut() {
            match m.burst {
                None if scan => {
                    let pipe = if m.kind == Utility::Gas { Mat::PaintYellow } else { Mat::PaintBlue };
                    if let Some(x) = (m.x0..m.x1).find(|&x| self.world.get(x, m.y + 1) != pipe) {
                        m.burst = Some((x, 0.0));
                        broke.push(m.kind);
                    }
                }
                None => {}
                Some((bx, t)) => {
                    let t2 = t + DT;
                    m.burst = Some((bx, t2));
                    match m.kind {
                        Utility::Gas => {
                            if t2 < FUSE_S {
                                flare.push((bx, m.y));
                            } else {
                                // The run: one blast per step, each way, until both ends.
                                let want = (((t2 - FUSE_S) / STEP_S) as i32 + 1) * STEP;
                                // Until the last blast has reached both ends.
                                while m.run < want && !(m.run > 0 && bx - (m.run - STEP) <= m.x0 && bx + (m.run - STEP) >= m.x1) {
                                    let r = m.run;
                                    let (l, rr) = ((bx - r).max(m.x0), (bx + r).min(m.x1));
                                    for x in [l, rr] {
                                        if !booms.iter().any(|b| b.0 as i32 == x) {
                                            booms.push((x as f32, m.y as f32));
                                        }
                                    }
                                    burn_out.push((l, rr, m.y));
                                    m.run += STEP;
                                }
                            }
                        }
                        Utility::Water => {
                            if t2 < GUSH_S {
                                gush.push((bx, m.y, 1.0 - t2 / GUSH_S));
                            }
                        }
                    }
                }
            }
        }
        for k in broke {
            self.act(if k == Utility::Gas { "gas_main" } else { "water_main" });
        }
        let rng = &mut self.vehicles.rng;
        for (bx, y) in flare {
            // A roaring jet out of the ground (or out of the hole, if it's covered).
            let Some(ey) = exit(&self.world, bx, y) else { continue };
            for _ in 0..6 {
                let s = self.world.rand_shade();
                let x = bx as f32 + rng.range(-2.0, 2.0);
                self.world.spawn(x, ey as f32, rng.range(-30.0, 30.0), -rng.range(300.0, 520.0), Mat::Fire, s);
            }
        }
        for (bx, y, k) in gush {
            let Some(ey) = exit(&self.world, bx, y) else { continue };
            let open = ey < ground;
            let n = 1 + (4.0 * k) as usize;
            for _ in 0..n {
                let s = self.world.rand_shade();
                let x = bx as f32 + rng.range(-2.0, 2.0);
                let up = if open { rng.range(200.0, 420.0) * (0.4 + 0.6 * k) } else { 10.0 };
                self.world.spawn(x, ey as f32, rng.range(-60.0, 60.0), -up, Mat::Water, s);
            }
        }
        // The pipe burns out behind the fireball.
        for (l, r, y) in burn_out {
            for x in l..=r {
                for yy in y..y + super::worldgen::PIPE {
                    if matches!(self.world.get(x, yy), Mat::PaintYellow) {
                        self.world.set(x, yy, Mat::Ash);
                    }
                }
            }
        }
        for (x, py) in booms {
            // Up through the ground at the pipe, then the blast at the surface
            // (never quite evenly: craters of different sizes, unevenly spaced).
            let x = x + self.vehicles.rng.range(-14.0, 14.0);
            let r = self.vehicles.rng.range(9.0, 18.0);
            self.world.damage(x, py + 1.0, r, 2500.0, (0.0, -320.0));
            let dy = self.vehicles.rng.range(-4.0, 6.0);
            self.explode_painted(x, (ground - 3) as f32 + dy, Mat::Paving);
            // A column of flame where it went.
            self.world.ignite(x as i32, ground - 14, 8);
        }
    }
}

/// The first open cell going up from a break at (x, y): where what's in the
/// pipe comes out. None if it's sealed (still pipe and earth all the way).
fn exit(w: &super::world::World, x: i32, y: i32) -> Option<i32> {
    use super::material::Kind;
    (0..140).map(|d| y + 1 - d).find(|&yy| matches!(w.get(x, yy).kind(), Kind::Empty | Kind::Gas))
}

#[cfg(test)]
mod tests {
    use super::super::game::Game;
    use super::super::material::Mat;
    use super::super::player::{Input, Player};
    use super::super::worldgen::Utility;
    use super::*;

    fn with_main(kind: Utility) -> (Game, usize) {
        for seed in 1..40 {
            let g = Game::new(seed, 3200, 900);
            if let Some(i) = g.street.mains.iter().position(|m| m.kind == kind && m.x1 - m.x0 > 300) {
                return (g, i);
            }
        }
        panic!("no long {kind:?} main in 40 streets");
    }

    #[test]
    fn mains_run_under_open_pavement() {
        let g = Game::new(3, 3200, 900);
        assert!(g.street.mains.iter().any(|m| m.kind == Utility::Gas), "a gas main");
        assert!(g.street.mains.iter().any(|m| m.kind == Utility::Water), "a water main");
        for m in &g.street.mains {
            let pipe = if m.kind == Utility::Gas { Mat::PaintYellow } else { Mat::PaintBlue };
            assert!((m.x0..m.x1).all(|x| g.world.get(x, m.y + 1) == pipe));
            assert!(m.y > g.street.ground, "under the street");
        }
    }

    #[test]
    fn a_broken_gas_main_goes_up_along_its_length() {
        let (mut g, i) = with_main(Utility::Gas);
        g.people.list.clear();
        g.vehicles.traffic = 0;
        g.vehicles.cars.clear();
        let m = g.street.mains[i].clone();
        g.player = Player::new(m.x0 as f32 - 600.0, g.street.ground as f32 - 1.0);
        let mid = (m.x0 + m.x1) / 2;
        g.world.damage(mid as f32, (m.y + 1) as f32, 5.0, 5000.0, (0.0, 0.0));
        let before = g.explosions;
        g.step(&Input::default());
        g.step(&Input::default());
        assert!(g.street.mains[i].burst.is_some(), "noticed");
        assert_eq!(g.explosions, before, "it flares first");
        for _ in 0..((FUSE_S + 4.0) / DT) as usize {
            g.step(&Input::default());
        }
        let len = m.x1 - m.x0;
        let n = g.explosions - before;
        assert!(n as i32 >= len / STEP, "{n} blasts along {len} cells");
        // Both ends are gone.
        for x in [m.x0 + 10, m.x1 - 10] {
            assert!((m.y - 2..m.y + 4).all(|y| g.world.get(x, y) != Mat::PaintYellow), "the pipe at {x} went");
        }
    }

    #[test]
    fn a_broken_water_main_gushes() {
        let (mut g, i) = with_main(Utility::Water);
        g.people.list.clear();
        g.vehicles.traffic = 0;
        g.vehicles.cars.clear();
        let m = g.street.mains[i].clone();
        let mid = (m.x0 + m.x1) / 2;
        g.player = Player::new(mid as f32 - 800.0, g.street.ground as f32 - 1.0);
        let water = g.world.count(Mat::Water);
        g.world.damage(mid as f32, (m.y + 1) as f32, 5.0, 5000.0, (0.0, 0.0));
        for _k in 0..300 {
            g.step(&Input::default());
        }
        assert!(g.world.count(Mat::Water) > water + 200, "water everywhere ({} -> {})", water, g.world.count(Mat::Water));
    }
}
