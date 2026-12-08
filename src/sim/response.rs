//! The response (Project Infringe's police, armed response, helicopter and
//! army, ported): witnesses phone in what they saw, cars bring officers to
//! where they think you are, officers take a firing line and shoot in bursts
//! (their rounds hit whatever is in the way: walls, glass, bystanders), the
//! helicopter circles and shoots from above. Cars and the helicopter wreck,
//! burn and explode. All of it as `impl Game` so it reaches every system.

use super::game::{Cue, Game};
use super::material::{Kind, Mat};
use super::people::{Happened, Role, State, CHEST, HEAD, L_HAND};
use super::player::{H, W};
use super::vehicles::{heli_sprite, Heli, VKind, Wreck};
use super::world::{World, DT};

#[derive(Clone, Debug)]
pub struct Tracer {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
    pub t: f32,
}

/// Nothing solid between a and b (furniture doesn't block sight).
pub fn line_clear(w: &World, a: (f32, f32), b: (f32, f32)) -> bool {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let n = dx.abs().max(dy.abs()).ceil() as i32;
    for k in 1..n {
        let t = k as f32 / n as f32;
        let (x, y) = ((a.0 + dx * t) as i32, (a.1 + dy * t) as i32);
        if !w.inside(x, y) {
            return false;
        }
        let i = w.idx(x as usize, y as usize);
        if Mat::from_u8(w.mat[i]).kind() == Kind::Solid && w.flags[i] & super::world::F_PROP == 0 {
            return false;
        }
    }
    true
}

impl Game {
    /// Called once a tick after people and bodies have moved.
    pub(crate) fn response_step(&mut self) {
        let you = self.player.chest();
        let ground = self.street.ground as f32;
        // Who can see you.
        let mut seen = false;
        // In your human form you're one of the crowd: nobody knows it's you.
        for p in self.people.list.iter().filter(|_| !self.disguised) {
            if p.alive && p.state == State::Up && p.role.fights() && p.fleeing <= 0.0 {
                let h = p.pts[HEAD];
                if (h.x - you.0).abs() < 560.0 && line_clear(&self.world, (h.x, h.y), you) {
                    seen = true;
                    break;
                }
            }
        }
        // Officers who see you hurt anyone report it on the spot.
        let list = &self.people.list;
        self.wanted.step(DT, you, seen, |id| list.iter().any(|p| p.id == id && p.alive && p.state == State::Up));
        let calling: Vec<u32> = self.wanted.calls.iter().map(|c| c.caller).collect();
        for p in self.people.list.iter_mut() {
            if p.calling && !calling.contains(&p.id) {
                p.calling = false;
            }
        }
        self.dispatch();
        self.fighters(seen);
        self.traffic();
        self.heli_step();
        self.wrecks_step();
        self.tracers.retain_mut(|t| {
            t.t -= DT;
            t.t > 0.0
        });
        // Down: the ship pulls you out after a moment.
        if self.player.down {
            self.down_t += DT;
            if self.down_t > 3.5 {
                self.down_t = 0.0;
                let (sx, sy) = self.street.start;
                let keep = (self.player.damage_k, self.player.max_health, self.player.poise);
                self.player = super::player::Player::new(sx, sy);
                self.player.damage_k = keep.0;
                self.player.max_health = keep.1;
                self.player.poise = keep.2;
                self.player.health = keep.1;
                self.wanted.stars = 0;
                self.wanted.calls.clear();
                self.wanted.last_known = None;
                self.wanted.notes.push("THE SHIP PULLED YOU OUT".into());
                self.cues.push(Cue::Recalled);
            }
        }
        let _ = ground;
    }

    /// A death you're blamed for: weigh it, and find who saw it.
    pub(crate) fn witness(&mut self, h: &Happened) {
        let Happened::Died { id, x, y, role, blamed } = *h else { return };
        if !blamed {
            return;
        }
        self.wanted.killed(role.innocent());
        let you = self.player.chest();
        let sight = 420.0 * self.sky.sight_k();
        let mut best: Option<(u32, f32, bool)> = None;
        for p in &self.people.list {
            if p.id == id || !p.alive || p.state != State::Up || p.believer {
                continue;
            }
            let h = p.pts[HEAD];
            let d = ((h.x - x).powi(2) + (h.y - y).powi(2)).sqrt();
            if d > sight || !line_clear(&self.world, (h.x, h.y), (x, y - 10.0)) {
                continue;
            }
            let officer = p.role.fights();
            if officer && line_clear(&self.world, (h.x, h.y), you) {
                best = Some((p.id, d, true));
                break;
            }
            if best.map(|b| d < b.1).unwrap_or(true) {
                best = Some((p.id, d, false));
            }
        }
        match best {
            Some((_, _, true)) => self.wanted.spotted(you),
            Some((caller, _, false)) => {
                self.wanted.witness(caller, self.player.x, self.player.y);
                if let Some(p) = self.people.list.iter_mut().find(|p| p.id == caller) {
                    p.calling = true;
                }
            }
            None => {}
        }
    }

    fn fighters_count(&self) -> usize {
        let on_foot = self.people.list.iter().filter(|p| p.alive && p.role.fights() && p.role != Role::Gang && p.state == State::Up).count();
        let coming: usize = self.vehicles.cars.iter().filter(|c| c.goal.is_some() && !c.arrived).map(|c| c.crew as usize).sum();
        on_foot + coming
    }

    fn dispatch(&mut self) {
        self.dispatch_t -= DT;
        let stars = self.wanted.stars;
        if stars == 0 || self.dispatch_t > 0.0 {
            return;
        }
        self.dispatch_t = 2.0;
        let Some((lx, _)) = self.wanted.last_known else { return };
        let ground = self.street.ground as f32;
        if self.fighters_count() < self.wanted.officers_wanted() {
            let rng = &mut self.vehicles.rng;
            let side = if rng.coin() { 1.0 } else { -1.0 };
            let ww = self.street.land_end as f32;
            let mut x = lx + side * 800.0;
            if x < 80.0 || x > ww - 80.0 {
                x = lx - side * 800.0;
            }
            let x = x.clamp(80.0, ww - 80.0);
            let from = (x - lx).signum();
            let (kind, crew, role) = match stars {
                1 => (VKind::Police, 2, Role::Police),
                2 | 3 => {
                    if rng.coin() {
                        (VKind::Swat, 3, Role::Swat)
                    } else {
                        (VKind::Police, 2, Role::Police)
                    }
                }
                _ => (VKind::Truck, 4, Role::Army),
            };
            let goal = lx + from * rng.range(170.0, 280.0);
            let id = self.vehicles.spawn(kind, x, ground, -from);
            if let Some(c) = self.vehicles.cars.iter_mut().find(|c| c.id == id) {
                c.goal = Some(goal);
                c.crew = crew;
                c.crew_role = role;
            }
        }
        if stars >= 3 && self.vehicles.heli.is_none() {
            let side = if self.vehicles.rng.coin() { 1.0 } else { -1.0 };
            self.vehicles.heli = Some(Heli {
                x: self.player.x + side * 900.0,
                y: ground - 520.0,
                vx: 0.0,
                vy: 0.0,
                hp: 2400.0,
                cool: 3.0,
                rotor: 0.0,
                cells: heli_sprite(),
                light: (self.player.x, self.player.y),
                leaving: false,
            });
            self.wanted.notes.push("HELICOPTER INBOUND".into());
        }
    }

    fn fighters(&mut self, _seen: bool) {
        let you = self.player.chest();
        let stars = self.wanted.stars;
        let target = self.wanted.last_known;
        let mut shots: Vec<(u32, (f32, f32), (f32, f32), f32, bool, f32)> = Vec::new();
        for i in 0..self.people.list.len() {
            let p = &self.people.list[i];
            if !p.alive || !p.role.fights() || p.held || (p.role == Role::Gang && !self.gang_hostile) || p.thrall > 0.0 || p.foe.is_some() {
                continue;
            }
            // A hostile gang fights you whatever the alert.
            let stars = if p.role == Role::Gang { stars.max(1) } else { stars };
            let id = p.id;
            if p.state != State::Up {
                continue;
            }
            let h = p.pts[HEAD];
            let dist = ((h.x - you.0).powi(2) + (h.y - you.1).powi(2)).sqrt();
            let sees = stars > 0 && !self.disguised && dist < 600.0 && line_clear(&self.world, (h.x, h.y), you);
            // Now and then pick a firing spot with a clear line to you.
            let replan = p.goal_x.is_none() || (self.world.tick + id as u64) % 40 == 0;
            let mut spot = None;
            if stars > 0 && replan {
                let side = if (p.x - self.player.x).abs() < 1.0 { if id % 2 == 0 { 1.0 } else { -1.0 } } else { (p.x - self.player.x).signum() };
                let heavy = matches!(p.role, Role::Swat | Role::Army);
                let range = if heavy { 200.0 } else { 140.0 } + (id % 5) as f32 * 22.0;
                let (tx, ty) = if sees { you } else { self.wanted.last_known.map(|(x, y)| (x, y - 30.0)).unwrap_or(you) };
                let eye = h.y - p.y;
                'search: for s in [side, -side] {
                    for off in [0.0, 50.0, -50.0, 100.0, 160.0, 230.0, -90.0] {
                        let x = tx + s * (range + off);
                        if x < 20.0 || x > self.street.land_end as f32 - 20.0 {
                            continue;
                        }
                        if line_clear(&self.world, (x, p.y + eye), (tx, ty)) {
                            spot = Some(x);
                            break 'search;
                        }
                    }
                }
                if spot.is_none() {
                    spot = Some(tx + side * range);
                }
            }
            let p = &mut self.people.list[i];
            if stars == 0 {
                // Stand down: back to the cars and away.
                p.goal_x = None;
                p.aim_at = None;
                p.walk_speed = 40.0;
                continue;
            }
            // Morale: break and run for a while when it goes bad.
            if p.morale < 0.25 && p.fleeing <= 0.0 {
                p.fleeing = 5.0;
                p.flee_from = self.player.x;
                p.morale = 0.6;
                p.aim_at = None;
                continue;
            }
            if spot.is_some() {
                p.goal_x = spot;
            }
            let _ = target;
            p.aim_at = if sees { Some(you) } else { None };
            let Some(gun) = p.armed.as_mut() else { continue };
            gun.cool -= DT;
            if gun.reloading > 0.0 {
                gun.reloading -= DT;
                p.crouch = (p.crouch + DT * 4.0).min(1.0);
                continue;
            }
            // GTA-style vehicle cover: crouch behind a nearby parked car between bursts, rise to peek and fire.
            let behind_car = self.vehicles.cars.iter().any(|c| {
                c.speed < 35.0
                    && (c.x - p.x).abs() < c.len * 0.62
                    && (you.0 - p.x).signum() == (c.x - p.x).signum()
            });
            if behind_car && gun.cool > gun.rate * 1.4 {
                p.crouch = (p.crouch + DT * 5.0).min(0.82);
            } else {
                p.crouch = (p.crouch - DT * 6.0).max(0.0);
            }
            let at_post = p.goal_x.map(|g| (g - p.x).abs() < 30.0).unwrap_or(false);
            if sees && at_post && gun.cool <= 0.0 && dist < 620.0 {
                gun.cool = gun.rate;
                gun.in_burst += 1;
                gun.ammo = gun.ammo.saturating_sub(1);
                if gun.in_burst >= gun.burst {
                    gun.in_burst = 0;
                    gun.cool = 0.8 + (id % 7) as f32 * 0.12;
                }
                if gun.ammo == 0 {
                    gun.ammo = gun.clip;
                    gun.reloading = gun.reload_s;
                }
                p.recoil = 1.0;
                let hand = p.pts[L_HAND];
                shots.push((id, (hand.x, hand.y), you, gun.spread, gun.rifle, gun.damage));
            }
        }
        for (id, from, at, spread, rifle, dmg) in shots {
            self.fire(id, from, at, spread, rifle, dmg);
        }
    }

    /// One round from `from` toward `at`: it stops at the first wall, body or you.
    pub(crate) fn fire(&mut self, shooter: u32, from: (f32, f32), at: (f32, f32), spread: f32, rifle: bool, dmg: f32) {
        let ang = (at.1 - from.1).atan2(at.0 - from.0) + self.vehicles.rng.range(-spread, spread) + self.vehicles.rng.range(-spread, spread) * 0.5;
        let (ux, uy) = (ang.cos(), ang.sin());
        let (mut x, mut y) = from;
        let mut end = (from.0 + ux * 700.0, from.1 + uy * 700.0);
        let half = W as f32 * 0.5;
        for k in 0..700 {
            x += ux;
            y += uy;
            let (cx, cy) = (x as i32, y as i32);
            if !self.world.inside(cx, cy) {
                end = (x, y);
                break;
            }
            // You.
            if !self.player.down && x > self.player.x - half && x < self.player.x + half && y > self.player.y - H as f32 && y < self.player.y {
                self.player.take_damage(dmg);
                end = (x, y);
                break;
            }
            // Anyone else in the line.
            if k % 2 == 0 {
                let mut hit = None;
                for p in &self.people.list {
                    if p.id == shooter || p.held {
                        continue;
                    }
                    let c = p.pts[CHEST];
                    if (c.x - x).abs() > 16.0 || (c.y - y).abs() > 30.0 {
                        continue;
                    }
                    if p.pts.iter().take(12).any(|q| (q.x - x).abs() < 2.5 && (q.y - y).abs() < 2.5) {
                        hit = Some(p.id);
                        break;
                    }
                }
                if hit.is_some() {
                    self.people.blame = false;
                    self.people.hit(&mut self.world, x, y, 4.0, if rifle { 260.0 } else { 170.0 }, (ux * 220.0, uy * 220.0));
                    self.people.blame = true;
                    end = (x, y);
                    break;
                }
            }
            // Rounds chip vehicles, shatter car windows and pop tyres.
            // Not the car the shooter is crouched behind: rounds clear it first.
            if k > 26 && k % 3 == 0 && self.vehicles.car_at(x, y, 0.0).is_some() {
                self.hit_vehicle(x, y, 4.0, if rifle { 95.0 } else { 65.0 }, (ux * 180.0, uy * 180.0));
                end = (x, y);
                break;
            }
            let i = self.world.idx(cx as usize, cy as usize);
            let m = Mat::from_u8(self.world.mat[i]);
            if m.kind() == Kind::Solid {
                // A bullet hole (glass shatters).
                self.world.damage(x, y, 1.6, if m == Mat::Glass { 60.0 } else { 70.0 }, (-ux * 120.0, -uy * 120.0 - 40.0));
                end = (x, y);
                break;
            }
        }
        self.tracers.push(Tracer { x0: from.0, y0: from.1, x1: end.0, y1: end.1, t: 0.06 });
        self.cues.push(Cue::Shot { x: from.0, y: from.1, rifle });
    }

    fn traffic(&mut self) {
        let ground = self.street.ground as f32;
        // Calm walkers keep to the pavement (cars pass them); the panicking,
        // the fighting and the cowering are out in the road.
        self.vehicles.in_road = self.people.list.iter().filter(|p| p.state == State::Up && !p.held && (p.y - ground).abs() < 50.0 && in_the_road(p)).map(|p| p.x).collect();
        let arrived = self.vehicles.step((self.player.x, self.player.y), ground, self.street.land_end as f32);
        for (x, y) in std::mem::take(&mut self.vehicles.honks) {
            self.cues.push(Cue::Horn { x, y });
        }
        // The response gets out.
        for (vid, x) in arrived {
            let Some(c) = self.vehicles.cars.iter().find(|c| c.id == vid) else { continue };
            let (crew, role, dir) = (c.crew, c.crew_role, c.dir);
            for k in 0..crew {
                let px = x - dir * (10.0 + k as f32 * 16.0);
                let id = self.people.spawn(px, ground - 0.01);
                if let Some(p) = self.people.list.iter_mut().find(|p| p.id == id) {
                    p.dress(role);
                }
            }
            if let Some(c) = self.vehicles.cars.iter_mut().find(|c| c.id == vid) {
                c.crew = 0;
            }
        }
        // Blown tyres throw rim sparks; badly battered engines trail smoke.
        for c in &self.vehicles.cars {
            if c.flat_tires > 0 && c.speed > 35.0 && self.world.tick % 3 == 0 {
                let s = self.world.rand_shade();
                self.world.spawn(c.x - c.dir * c.len * 0.28, c.y - 2.0, -c.dir * 80.0, -55.0, Mat::Fire, s);
            }
            if c.hp < 700.0 && self.world.tick % 5 == 0 {
                let s = self.world.rand_shade();
                self.world.spawn(c.x + c.dir * c.len * 0.3, c.y - c.height * 0.65, -c.dir * 25.0, -50.0, Mat::Smoke, s);
            }
        }
        // Self-preservation dive reflex: alert fighters and pedestrians leap clear of speeding cars; others get run down.
        let mut runs = Vec::new();
        let mut dives = Vec::new();
        for c in &self.vehicles.cars {
            if c.speed < 90.0 {
                continue;
            }
            let front = c.x + c.dir * c.len * 0.5;
            for p in &self.people.list {
                if p.state != State::Up || p.held {
                    continue;
                }
                let (px, py) = p.centre();
                if (py - ground).abs() >= 50.0 {
                    continue;
                }
                if !in_the_road(p) {
                    continue;
                }
                let ahead = (px - front) * c.dir;
                if c.speed > 170.0 && (14.0..52.0).contains(&ahead) && (p.role.fights() || p.fleeing > 0.0) {
                    dives.push((p.id, -c.dir));
                } else if ahead.abs() < 8.0 {
                    runs.push((px, py, c.dir * c.speed));
                }
            }
        }
        for (pid, back_dir) in dives {
            if let Some(p) = self.people.list.iter_mut().find(|p| p.id == pid && p.state == State::Up) {
                p.go_limp();
                for q in p.pts.iter_mut() {
                    q.px = q.x - back_dir * 130.0 * DT;
                    q.py = q.y + 165.0 * DT;
                }
            }
        }
        if !runs.is_empty() {
            self.people.blame = false;
            for (x, y, v) in runs {
                self.people.hit(&mut self.world, x, y, 18.0, v.abs() * 2.2, (v * 1.4, -v.abs() * 0.6));
                self.cues.push(Cue::Smash { x, y });
            }
            self.people.blame = true;
        }
        // Thrown bodies and pieces hitting a car wreck it.
        let mut wreck = Vec::new();
        for p in &self.people.list {
            if p.thrown_t <= 0.0 || p.held {
                continue;
            }
            let q = p.pts[CHEST];
            let sp = ((q.x - q.px).powi(2) + (q.y - q.py).powi(2)).sqrt() / DT;
            if sp > 300.0 {
                if let Some(id) = self.vehicles.car_at(q.x, q.y, 2.0) {
                    wreck.push((id, ((q.x - q.px) / DT * 0.5, (q.y - q.py) / DT * 0.5), sp * sp * 0.01));
                }
            }
        }
        for c in self.bodies.crashes.clone() {
            if let Some(id) = self.vehicles.car_at(c.x, c.y, c.radius) {
                wreck.push((id, (c.vx * 0.5, c.vy * 0.3), c.energy * 2.0));
            }
        }
        for (id, v, e) in wreck {
            self.wreck_car(id, v, e);
        }
    }

    /// A blow to whatever vehicle is at (x, y). Returns whether there was one.
    pub(crate) fn hit_vehicle(&mut self, x: f32, y: f32, r: f32, energy: f32, push: (f32, f32)) -> bool {
        if let Some(id) = self.vehicles.car_at(x, y, r) {
            let should_wreck = {
                let car = self.vehicles.cars.iter_mut().find(|c| c.id == id).unwrap();
                car.hp -= energy;
                car.deform(x, y, r, energy, push, &mut self.world);
                car.hp <= 0.0 || energy > 900.0
            };
            self.cues.push(Cue::CarHit { x, y });
            if should_wreck {
                self.wreck_car(id, push, energy);
            }
            return true;
        }
        if let Some(h) = self.vehicles.heli.as_mut() {
            if h.contains(x, y, r) {
                h.hp -= energy;
                self.cues.push(Cue::CarHit { x, y });
                if h.hp <= 0.0 {
                    self.down_heli(push);
                }
                return true;
            }
        }
        false
    }

    /// The car leaves the road as a piece of the world, flying, burning.
    pub(crate) fn wreck_car(&mut self, id: u32, push: (f32, f32), energy: f32) {
        let Some(c) = self.vehicles.remove(id) else { return };
        let cells: Vec<(i32, i32, Mat, u8)> = c.cells.iter().map(|v| ((c.x as i32) + v.dx as i32, (c.y as i32 - 1) + v.dy as i32, v.mat, v.shade)).collect();
        let k = (energy / 1500.0).clamp(0.3, 2.0);
        let (vx, vy) = (push.0 * k + c.dir * c.speed * 0.8, push.1 * k - 80.0 * k);
        let police = c.police();
        let paint = c.paint;
        if let Some(h) = self.bodies.make_from_cells(&mut self.world, &cells, vx, vy, push.0.signum() * 2.0 * k) {
            let burn = if energy > 3000.0 { 0.15 } else { 3.0 + self.vehicles.rng.range(0.0, 2.5) };
            self.vehicles.wrecks.push(Wreck { h, x: c.x, y: c.y - c.height * 0.5, burn, police, paint });
        }
        // Whoever was inside the response car gets out the hard way.
        for k in 0..c.crew {
            let id = self.people.spawn(c.x + k as f32 * 10.0, c.y - 1.0);
            if let Some(p) = self.people.list.iter_mut().find(|p| p.id == id) {
                p.dress(c.crew_role);
                p.go_limp();
            }
        }
        if police {
            self.police_vehicles += 1;
        }
        self.alarm(c.x, c.y, 500.0);
    }

    fn down_heli(&mut self, push: (f32, f32)) {
        let Some(h) = self.vehicles.heli.take() else { return };
        let cells: Vec<(i32, i32, Mat, u8)> = h.cells.iter().map(|v| ((h.x as i32) + v.dx as i32, (h.y as i32) + v.dy as i32, v.mat, v.shade)).collect();
        if let Some(b) = self.bodies.make_from_cells(&mut self.world, &cells, h.vx + push.0 * 0.4, h.vy + push.1 * 0.4, 3.0) {
            self.vehicles.wrecks.push(Wreck { h: b, x: h.x, y: h.y, burn: 6.0, police: true, paint: Mat::PaintBlue });
        }
        self.police_vehicles += 1;
        self.wanted.notes.push("HELICOPTER DOWN".into());
        self.cues.push(Cue::Explosion { x: h.x, y: h.y });
    }

    fn heli_step(&mut self) {
        let ground = self.street.ground as f32;
        let you = self.player.chest();
        if let Some(h) = self.vehicles.heli.as_mut() {
            if self.wanted.stars < 2 {
                h.leaving = true;
            }
        }
        let target = if self.wanted.stars > 0 { you } else { (self.player.x, ground) };
        self.vehicles.step_heli(target, ground);
        let mut shot = None;
        let mut gone = false;
        if let Some(h) = self.vehicles.heli.as_mut() {
            if h.leaving && (h.x - self.player.x).abs() > 1500.0 {
                gone = true;
            } else if !h.leaving && h.cool <= 0.0 {
                h.cool = 1.4;
                let from = (h.x + if h.x < you.0 { 30.0 } else { -30.0 }, h.y + 12.0);
                if line_clear(&self.world, from, you) {
                    shot = Some(from);
                }
            }
        }
        if gone {
            self.vehicles.heli = None;
        }
        if let Some(from) = shot {
            self.fire(0, from, you, 0.03, true, 7.0);
        }
        // Thrown things hit it.
        let hit = if let Some(h) = &self.vehicles.heli {
            let mut e = 0.0;
            for p in &self.people.list {
                if p.thrown_t > 0.0 {
                    let q = p.pts[CHEST];
                    if h.contains(q.x, q.y, 4.0) {
                        e += 900.0;
                    }
                }
            }
            for p in &self.bodies.pieces {
                let b = &self.bodies.pw.bodies[p.h];
                let t = b.translation() * super::world::CELLS_PER_M;
                if b.linvel().length() > 6.0 && h.contains(t.x, t.y, p.size * 0.5) {
                    e += 2500.0;
                }
            }
            e
        } else {
            0.0
        };
        if hit > 0.0 {
            self.hit_vehicle(self.vehicles.heli.as_ref().unwrap().x, self.vehicles.heli.as_ref().unwrap().y, 0.0, hit, (0.0, 0.0));
        }
    }

    fn wrecks_step(&mut self) {
        let mut boom = Vec::new();
        for wr in self.vehicles.wrecks.iter_mut() {
            if let Some((x, y)) = self.bodies.position(wr.h) {
                wr.x = x;
                wr.y = y;
            }
            wr.burn -= DT;
            // Flames and smoke off it.
            let rng = &mut self.vehicles.rng;
            for _ in 0..3 {
                let (fx, fy) = (wr.x + rng.range(-20.0, 20.0), wr.y + rng.range(-12.0, 4.0));
                let s = self.world.rand_shade();
                let m = if rng.chance(0.7) { Mat::Fire } else { Mat::Smoke };
                self.world.spawn(fx, fy, rng.range(-20.0, 20.0), rng.range(-90.0, -30.0), m, s);
            }
            if wr.burn <= 0.0 {
                boom.push((wr.x, wr.y, wr.paint));
            }
        }
        self.vehicles.wrecks.retain(|w| w.burn > 0.0);
        for (x, y, paint) in boom {
            self.explode_painted(x, y, paint);
        }
    }

    /// A fuel tank goes: everything near is thrown, burnt, broken.
    pub fn explode(&mut self, x: f32, y: f32) {
        self.explode_painted(x, y, Mat::Metal);
    }

    pub fn explode_painted(&mut self, x: f32, y: f32, paint: Mat) {
        self.explosions += 1;
        // A blast beside the train knocks it off the rails.
        if let (Some(t), Some(l)) = (self.train.as_mut(), self.street.line) {
            if t.contains(x, y, l.rail_y as f32, 90.0) {
                t.struck = true;
            }
        }
        self.world.damage(x, y, 30.0, 1100.0, (0.0, -260.0));
        self.world.ignite(x as i32, y as i32 - 8, 10);
        // Shear off scorched painted bonnet/door panels that fly outward as rigid shrapnel.
        for side in [-1i32, 1] {
            let mut panel = Vec::new();
            let bx = x as i32 + side * 14;
            let by = y as i32 - 14;
            for dy in 0..4 {
                for dx in 0..10 {
                    panel.push((bx + dx, by + dy, paint, 96));
                }
            }
            let vx = side as f32 * self.vehicles.rng.range(360.0, 620.0);
            let vy = -self.vehicles.rng.range(260.0, 480.0);
            self.bodies.make_from_cells(&mut self.world, &panel, vx, vy, side as f32 * 6.0);
        }
        let rng = &mut self.vehicles.rng;
        for _ in 0..260 {
            let a = rng.range(0.0, 6.283);
            let sp = rng.range(80.0, 520.0);
            let s = self.world.rand_shade();
            let m = if rng.chance(0.6) { Mat::Fire } else { Mat::Smoke };
            self.world.spawn(x, y, a.cos() * sp, a.sin() * sp - 120.0, m, s);
        }
        for side in [-1.0f32, 1.0] {
            self.people.hit(&mut self.world, x + side * 30.0, y - 10.0, 60.0, 1500.0, (side * 700.0, -500.0));
        }
        let (cx, cy) = self.player.chest();
        let d = ((cx - x).powi(2) + (cy - y).powi(2)).sqrt();
        if d < 110.0 {
            self.player.take_damage(50.0 * (1.0 - d / 110.0));
            let k = (1.0 - d / 110.0) * 600.0;
            self.player.vx += (cx - x).signum() * k;
            self.player.vy -= k * 0.6;
        }
        // Chains: cars near it go too.
        let near: Vec<u32> = self.vehicles.cars.iter().filter(|c| (c.x - x).abs() < 140.0 && (c.y - y).abs() < 120.0).map(|c| c.id).collect();
        for id in near {
            let dir = if let Some(c) = self.vehicles.cars.iter().find(|c| c.id == id) { (c.x - x).signum() } else { 1.0 };
            self.wreck_car(id, (dir * 400.0, -300.0), 1200.0);
        }
        if let Some(h) = &self.vehicles.heli {
            if (h.x - x).abs() < 120.0 && (h.y - y).abs() < 120.0 {
                self.down_heli((0.0, -200.0));
            }
        }
        self.bodies.check(x as i32 - 70, y as i32 - 70, x as i32 + 70, y as i32 + 70);
        self.alarm(x, y, 800.0);
        self.hitstop = self.hitstop.max(0.09);
        self.cues.push(Cue::Explosion { x, y });
        if (x - self.player.x).abs() < 400.0 {
            self.impact(0.6);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::game::Game;
    use super::super::people::{Role, State};
    use super::super::player::Input;
    use super::super::vehicles::VKind;

    fn quiet() -> Game {
        let mut g = Game::new(3, 2400, 800);
        g.people.list.clear();
        g.vehicles.traffic = 0;
        g.vehicles.cars.clear();
        // An open stretch: no buildings in the first 1400 cells.
        let gy = g.street.ground;
        for y in 0..gy {
            for x in 0..1600 {
                g.world.set(x, y, super::super::material::Mat::Air);
            }
        }
        g.player = super::super::player::Player::new(700.0, gy as f32 - 0.01);
        for _ in 0..10 {
            g.step(&Input::default());
        }
        g
    }

    #[test]
    fn a_witness_calls_it_in_and_police_come_and_shoot() {
        let mut g = quiet();
        let y = g.street.ground as f32 - 0.01;
        let victim = g.people.spawn(716.0, y);
        let witness = g.people.spawn(860.0, y);
        for p in g.people.list.iter_mut() {
            p.walk_speed = 0.0;
        }
        for _ in 0..5 {
            g.step(&Input::default());
        }
        // Kill the victim with a haymaker.
        for _ in 0..50 {
            g.step(&Input { punch: true, aim: (1.0, 0.0), ..Default::default() });
        }
        g.step(&Input { aim: (1.0, 0.0), ..Default::default() });
        if std::env::var("DBG").is_ok() {
            let v = g.people.get(victim).unwrap();
            println!("player {:.0},{:.0} charge {} victim {:?} state {:?} alive {} log {:?}", g.player.x, g.player.y, g.player.charge, v.centre(), v.state, v.alive, g.player.events);
        }
        for _ in 0..30 {
            g.step(&Input::default());
        }
        assert!(!g.people.get(victim).unwrap().alive, "the victim died");
        assert_eq!(g.wanted.calls.len(), 1, "the witness is on the phone");
        assert!(g.people.get(witness).unwrap().alive);
        for _ in 0..(7 * 60) {
            g.step(&Input::default());
        }
        assert_eq!(g.wanted.stars, 1, "reported");
        // A police car comes, two officers get out and start shooting.
        let mut officers = 0;
        let h0 = g.player.health;
        let mut hurt = false;
        for _ in 0..(25 * 60) {
            g.step(&Input::default());
            officers = officers.max(g.people.list.iter().filter(|p| p.role == Role::Police && p.alive && p.state == State::Up).count());
            hurt |= g.player.health < h0;
            if hurt && officers >= 2 {
                break;
            }
        }
        assert!(officers >= 2, "officers arrived ({officers})");
        assert!(hurt, "and they shot you");
    }

    #[test]
    fn killing_the_caller_cuts_the_call() {
        let mut g = quiet();
        let y = g.street.ground as f32 - 0.01;
        g.people.spawn(716.0, y);
        let w = g.people.spawn(880.0, y);
        for p in g.people.list.iter_mut() {
            p.walk_speed = 0.0;
        }
        for _ in 0..50 {
            g.step(&Input { punch: true, aim: (1.0, 0.0), ..Default::default() });
        }
        g.step(&Input { aim: (1.0, 0.0), ..Default::default() });
        for _ in 0..10 {
            g.step(&Input::default());
        }
        assert_eq!(g.wanted.calls.len(), 1);
        // Silence them.
        let c = g.people.get(w).unwrap().centre();
        g.people.hit(&mut g.world, c.0, c.1, 20.0, 3000.0, (300.0, -100.0));
        for _ in 0..(8 * 60) {
            g.step(&Input::default());
        }
        assert_eq!(g.wanted.stars, 0, "no report");
        assert!(g.wanted.notes.iter().any(|n| n == "CALL CUT OFF"));
    }

    #[test]
    fn a_punched_car_wrecks_burns_and_explodes() {
        let mut g = quiet();
        let y = g.street.ground as f32;
        let id = g.vehicles.spawn(VKind::Saloon, 780.0, y, -1.0);
        g.vehicles.cars[0].speed = 0.0;
        g.vehicles.cars[0].cruise = 0.0;
        g.step(&Input::default());
        let c = g.player.chest();
        assert!(g.hit_vehicle(c.0 + 40.0, c.1, 10.0, 1600.0, (600.0, -200.0)), "hit it");
        assert!(g.vehicles.cars.iter().all(|c| c.id != id), "wrecked");
        assert_eq!(g.vehicles.wrecks.len(), 1, "burning");
        for _ in 0..(6 * 60) {
            g.step(&Input::default());
        }
        assert_eq!(g.explosions, 1, "it went up");
    }

    #[test]
    fn sub_wreck_blows_shatter_windscreen_and_pop_tires() {
        let mut g = quiet();
        let y = g.street.ground as f32;
        let id = g.vehicles.spawn(VKind::Saloon, 780.0, y, 1.0);
        let glass_before = g.vehicles.cars[0].cells.iter().filter(|c| c.mat == super::super::material::Mat::Glass).count();
        let cruise_before = g.vehicles.cars[0].cruise;
        // Shoot out the cabin glass.
        assert!(g.hit_vehicle(785.0, y - 28.0, 10.0, 120.0, (200.0, 0.0)));
        // Shoot the front wheel.
        assert!(g.hit_vehicle(815.0, y - 8.0, 10.0, 120.0, (200.0, 0.0)));
        let c = g.vehicles.cars.iter().find(|c| c.id == id).expect("still intact");
        let glass_after = c.cells.iter().filter(|cl| cl.mat == super::super::material::Mat::Glass).count();
        assert!(glass_after < glass_before, "windscreen shattered ({glass_before} -> {glass_after})");
        assert!(c.flat_tires >= 1 && c.cruise < cruise_before * 0.6, "tyre blown and slowed");
    }
}

/// Out in the road rather than on the pavement: running, fighting, cowering.
fn in_the_road(p: &super::people::Person) -> bool {
    p.fleeing > 0.0 || p.role.fights() || p.foe.is_some() || p.act == super::people::Act::Cower
}
