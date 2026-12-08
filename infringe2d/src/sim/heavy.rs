//! Heavy things in your hands: lift a whole car or bus off the road (RMB on
//! it), tear big chunks out of buildings, and either throw them (RMB) or
//! swing them (LMB) in a wide arc that flattens people, caves walls and
//! knocks cars over. A thrown car flies in the street's layer (in front of
//! the buildings, like traffic), then lands as a burning wreck that goes up.

use super::game::{Cue, Game, Held};
use super::material::Mat;
use super::world::DT;

/// Seconds a swing takes, and how far from your chest the thing travels.
pub const SWING_S: f32 = 0.28;
pub const SWING_R: f32 = 56.0;
/// What a swing puts into each person it meets, and into walls.
pub const SWING_J: f32 = 3200.0;
pub const SWING_WALL: f32 = 900.0;
/// A thrown car burns this long after it lands before it goes up.
pub const CAR_FUSE_S: f32 = 1.2;
/// How big a lump you tear out of a wall (radius, cells).
pub const CHUNK_R: f32 = 16.0;

impl Game {
    /// Pick up the car or bus under your hand: it stays a car (in the
    /// street's layer, in front of the buildings), held overhead.
    pub fn lift_car(&mut self, x: f32, y: f32) -> bool {
        let Some(id) = self.vehicles.car_at(x, y, 12.0) else { return false };
        let Some(mut c) = self.vehicles.remove(id) else { return false };
        // Whoever was inside the response car falls out.
        for k in 0..c.crew {
            let pid = self.people.spawn(c.x + k as f32 * 10.0, c.y - 1.0);
            if let Some(p) = self.people.list.iter_mut().find(|p| p.id == pid) {
                p.dress(c.crew_role);
                p.go_limp();
            }
        }
        c.crew = 0;
        c.siren = false;
        self.cues.push(Cue::Rip { x: c.x, y: c.y - c.height * 0.5 });
        self.people.alarm(c.x, c.y, 600.0);
        self.impact(0.35);
        self.carried_car = Some(c);
        self.held = Held::Car;
        true
    }

    /// Thrown cars in flight: they mow down who they pass, knock other cars
    /// over, and when they land or hit a wall they become a burning wreck
    /// that goes up soon after.
    pub(crate) fn flying_step(&mut self) {
        if self.vehicles.flying.is_empty() {
            return;
        }
        let ground = self.street.ground as f32;
        let mut done: Vec<usize> = Vec::new();
        let mut flying = std::mem::take(&mut self.vehicles.flying);
        for (i, f) in flying.iter_mut().enumerate() {
            f.vy += 245.0 * DT;
            let (nx, ny) = (f.car.x + f.vx * DT, f.car.y + f.vy * DT);
            let (half, h) = (f.car.len * 0.5, f.car.height);
            // People in the way.
            let mut struck = Vec::new();
            for p in &self.people.list {
                if f.hit.contains(&p.id) || !p.alive && p.state != super::people::State::Up {
                    continue;
                }
                if p.pts.iter().take(12).any(|q| (q.x - nx).abs() < half && q.y > ny - h && q.y < ny + 2.0) {
                    struck.push(p.id);
                }
            }
            for id in struck {
                f.hit.push(id);
                if let Some((px, py)) = self.people.get(id).map(|p| p.centre()) {
                    self.people.only = Some(id);
                    self.people.hit(&mut self.world, px, py, 16.0, 2800.0, (f.vx, f.vy - 200.0));
                    self.people.only = None;
                    self.cues.push(Cue::Hit { x: px, y: py, heavy: true });
                }
            }
            // The train: knocked off the rails.
            if let (Some(t), Some(l)) = (self.train.as_mut(), self.street.line) {
                if t.contains(nx, ny - h * 0.5, l.rail_y as f32, half) {
                    t.struck = true;
                }
            }
            // Other cars go over.
            let others: Vec<u32> = self.vehicles.cars.iter().filter(|c| (c.x - nx).abs() < half + c.len * 0.5 && (c.y - c.height * 0.5 - (ny - h * 0.5)).abs() < (h + c.height) * 0.5).map(|c| c.id).collect();
            for id in others {
                self.wreck_car(id, (f.vx * 0.6, -250.0), 2600.0);
            }
            // A wall in front (the leading edge, at three heights), or the street.
            let lead = nx + f.vx.signum() * half;
            let wall = [0.2f32, 0.5, 0.8].iter().any(|k| {
                let m = self.world.get(lead as i32, (ny - h * k) as i32);
                matches!(m.kind(), super::material::Kind::Solid) && m != Mat::Glass
            });
            f.car.x = nx;
            f.car.y = ny.min(ground);
            if wall || ny >= ground {
                if wall {
                    self.world.damage(lead, ny - h * 0.5, 26.0, 1600.0, (f.vx * 0.5, -100.0));
                    let (lx, ly) = (lead as i32, (ny - h * 0.5) as i32);
                    self.bodies.check(lx - 40, ly - 40, lx + 40, ly + 40);
                }
                done.push(i);
            }
        }
        for &i in done.iter().rev() {
            let f = flying.swap_remove(i);
            let c = f.car;
            let cells: Vec<(i32, i32, Mat, u8)> = c.cells.iter().map(|v| ((c.x as i32) + v.dx as i32, (c.y as i32 - 1) + v.dy as i32, v.mat, v.shade)).collect();
            self.impact(0.7);
            self.cues.push(Cue::Slam { x: c.x, y: c.y, speed: (f.vx * f.vx + f.vy * f.vy).sqrt() });
            match self.bodies.make_from_cells(&mut self.world, &cells, f.vx * 0.35, -60.0, f.vx.signum() * 2.0) {
                Some(h) => self.vehicles.wrecks.push(super::vehicles::Wreck { h, x: c.x, y: c.y - c.height * 0.5, burn: CAR_FUSE_S, police: c.police(), paint: c.paint }),
                None => self.explode_painted(c.x, c.y - c.height * 0.5, c.paint),
            }
            self.people.alarm(c.x, c.y, 600.0);
        }
        self.vehicles.flying = flying;
    }

    /// Where a swung thing is this instant: an arc from behind your head,
    /// over the top and down in front, on the side you're aiming.
    pub fn swing_point(&self) -> Option<(f32, f32)> {
        if self.swing_t <= 0.0 {
            return None;
        }
        let (cx, cy) = self.player.chest();
        let f = 1.0 - self.swing_t / SWING_S;
        let a = (-150.0 + 190.0 * f).to_radians();
        let reach = SWING_R + self.carried_car.as_ref().map(|c| c.len * 0.35).unwrap_or(0.0);
        Some((cx + self.swing_dir * a.cos() * reach, cy + a.sin() * reach))
    }

    /// One tick of a swing: whatever the held thing passes through gets it.
    pub(crate) fn swing_step(&mut self) {
        if self.swing_t <= 0.0 {
            return;
        }
        let Some((x, y)) = self.swing_point() else { return };
        let (cx, cy) = self.player.chest();
        let (tx, ty) = ((x - cx) / SWING_R, (y - cy) / SWING_R);
        // Along the arc's travel.
        let push = (-ty * self.swing_dir * 700.0 + self.swing_dir * 300.0, tx * self.swing_dir * 700.0);
        let big = self.carried_car.is_some();
        let r = if big { 34.0 } else { 22.0 };
        let mut struck = Vec::new();
        for p in &self.people.list {
            if self.swing_hit.contains(&p.id) || p.held {
                continue;
            }
            if p.pts.iter().take(12).any(|q| (q.x - x).abs() < r && (q.y - y).abs() < r) {
                struck.push(p.id);
            }
        }
        for id in struck {
            self.swing_hit.push(id);
            if let Some(q) = self.people.get(id).map(|p| p.centre()) {
                let j = SWING_J * if big { 1.6 } else { 1.0 } * self.mods.throw;
                self.people.only = Some(id);
                self.people.hit(&mut self.world, q.0, q.1, 14.0, j, push);
                self.people.only = None;
                self.cues.push(Cue::Hit { x: q.0, y: q.1, heavy: true });
                self.hitstop = self.hitstop.max(0.07);
                self.impact(0.5);
            }
        }
        // Walls cave where it passes; cars in the way go over.
        let broke = self.world.damage(x, y, r * 0.6, SWING_WALL * if big { 1.5 } else { 1.0 }, push);
        if broke > 0 {
            let (rx, ry) = (x as i32, y as i32);
            let ri = r as i32 + 6;
            self.bodies.check(rx - ri, ry - ri, rx + ri, ry + ri);
        }
        if let Some(id) = self.vehicles.car_at(x, y, r * 0.5) {
            self.wreck_car(id, push, 2600.0);
            self.impact(0.6);
        }
        self.swing_t = (self.swing_t - DT).max(0.0);
        if self.swing_t <= 0.0 {
            self.swing_hit.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::game::{Game, Held};
    use super::super::player::{Input, Player};
    use super::super::vehicles::VKind;
    use super::*;

    fn open() -> Game {
        let mut g = Game::new(3, 2400, 800);
        g.people.list.clear();
        g.vehicles.traffic = 0;
        g.vehicles.cars.clear();
        g.events.enabled = false;
        g.clear_lot(0, 1400);
        let gy = g.street.ground;
        for yy in gy..gy + 90 {
            for xx in 0..1400 {
                if g.world.get(xx, yy) == Mat::Air {
                    g.world.set(xx, yy, Mat::Concrete);
                }
            }
        }
        g.player = Player::new(400.0, gy as f32 - 1.0);
        g
    }

    fn press(g: &mut Game, inp: Input) {
        g.step(&inp);
        g.step(&Input { aim: inp.aim, ..Default::default() });
    }

    #[test]
    fn lift_a_bus_and_throw_it_down_the_street() {
        let mut g = open();
        let gy = g.street.ground as f32;
        g.vehicles.spawn(VKind::Bus, 470.0, gy, -1.0);
        g.vehicles.cars[0].speed = 0.0;
        g.vehicles.cars[0].cruise = 0.0;
        press(&mut g, Input { grab: true, aim: (1.0, 0.0), ..Default::default() });
        assert_eq!(g.held, Held::Car, "lifted");
        assert!(g.vehicles.cars.is_empty(), "off the road");
        for _ in 0..20 {
            g.step(&Input { aim: (1.0, -0.3), ..Default::default() });
        }
        let c = g.carried_car.as_ref().unwrap();
        assert!(c.y < g.player.y - 40.0, "held overhead ({} vs feet {})", c.y, g.player.y);
        // Someone down the street.
        let victim = g.people.spawn(760.0, gy - 1.0);
        press(&mut g, Input { grab: true, aim: (1.0, -0.3), ..Default::default() });
        assert_eq!(g.held, Held::None, "thrown");
        assert_eq!(g.vehicles.flying.len(), 1, "in the air");
        let x0 = g.vehicles.flying[0].car.x;
        let booms = g.explosions;
        let mut landed_at = None;
        for _ in 0..400 {
            g.step(&Input::default());
            if landed_at.is_none() && g.vehicles.flying.is_empty() {
                landed_at = g.vehicles.wrecks.first().map(|w| w.x);
            }
        }
        let lx = landed_at.expect("it landed as a wreck");
        assert!(lx > x0 + 150.0, "it flew ({x0} -> {lx})");
        assert!(g.explosions > booms, "and went up");
        let _ = victim;
    }

    #[test]
    fn a_car_thrown_low_mows_down_who_it_meets() {
        let mut g = open();
        let gy = g.street.ground as f32;
        g.vehicles.spawn(VKind::Hatch, 440.0, gy, -1.0);
        g.vehicles.cars[0].speed = 0.0;
        g.vehicles.cars[0].cruise = 0.0;
        press(&mut g, Input { grab: true, aim: (1.0, 0.0), ..Default::default() });
        assert_eq!(g.held, Held::Car);
        let ids: Vec<u32> = (0..2).map(|k| g.people.spawn(500.0 + k as f32 * 10.0, gy - 1.0)).collect();
        // Aimed down at them, as the mouse would be.
        press(&mut g, Input { grab: true, aim: (1.0, 0.45), ..Default::default() });
        for _ in 0..60 {
            g.step(&Input::default());
        }
        let down = ids.iter().filter(|id| g.people.get(**id).map(|p| !p.alive || p.state != super::super::people::State::Up).unwrap_or(true)).count();
        assert_eq!(down, 2, "both went down");
    }

    #[test]
    fn swing_a_chunk_of_wall_through_a_crowd() {
        let mut g = open();
        let gy = g.street.ground;
        // A brick wall to tear at, and people on the other side of you.
        for yy in gy - 60..gy {
            for xx in 330..360 {
                g.world.set(xx, yy, Mat::Brick);
            }
        }
        g.player = Player::new(380.0, gy as f32 - 1.0);
        press(&mut g, Input { grab: true, aim: (-1.0, -0.2), ..Default::default() });
        assert!(matches!(g.held, Held::Piece(_)), "a chunk came away ({:?})", g.held);
        for _ in 0..10 {
            g.step(&Input { aim: (1.0, 0.0), ..Default::default() });
        }
        let ids: Vec<u32> = (0..3).map(|k| g.people.spawn(424.0 + k as f32 * 9.0, gy as f32 - 1.0)).collect();
        for p in g.people.list.iter_mut() {
            p.walk_speed = 0.0;
        }
        press(&mut g, Input { punch: true, aim: (1.0, 0.0), ..Default::default() });
        for _ in 0..30 {
            g.step(&Input { aim: (1.0, 0.0), ..Default::default() });
        }
        assert!(matches!(g.held, Held::Piece(_)), "still in hand after the swing");
        let down = ids.iter().filter(|id| g.people.get(**id).map(|p| !p.alive || p.state != super::super::people::State::Up).unwrap_or(true)).count();
        assert!(down >= 2, "the swing flattened them ({down}/3)");
    }
}
