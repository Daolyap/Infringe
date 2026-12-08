//! Vehicles: traffic along the street, police cars, armed-response vans and
//! army trucks bringing the response, and the police helicopter. While
//! whole they drive as sprites of cells over the street; hit hard they are
//! stamped into the world as a rigid piece (a wreck that keeps its paint),
//! catch fire, and explode.

use super::material::Mat;
use super::people::Role;
use super::rng::Rng;
use super::world::DT;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VKind {
    Hatch,
    Saloon,
    Van,
    Police,
    Swat,
    Truck,
    /// A red double-decker.
    Bus,
}

#[derive(Clone, Copy, Debug)]
pub struct VCell {
    pub dx: i16,
    pub dy: i16,
    pub mat: Mat,
    pub shade: u8,
}

#[derive(Clone)]
pub struct Vehicle {
    pub id: u32,
    pub kind: VKind,
    /// Bottom centre (cells), the way it faces (+1 right), speed (cells/s).
    pub x: f32,
    pub y: f32,
    pub dir: f32,
    pub speed: f32,
    pub cruise: f32,
    pub cells: Vec<VCell>,
    pub len: f32,
    pub height: f32,
    /// Lights and siren (police).
    pub siren: bool,
    /// Where it's going to stop (the response), and who gets out.
    pub goal: Option<f32>,
    pub crew: u8,
    pub crew_role: Role,
    pub arrived: bool,
    pub hp: f32,
    pub parked_t: f32,
    /// Until the horn can sound again.
    pub horn_t: f32,
    pub flat_tires: u8,
    pub paint: Mat,
}

impl Vehicle {
    pub fn bbox(&self) -> (f32, f32, f32, f32) {
        (self.x - self.len * 0.5, self.y - self.height, self.x + self.len * 0.5, self.y)
    }
    pub fn contains(&self, x: f32, y: f32, pad: f32) -> bool {
        let (x0, y0, x1, y1) = self.bbox();
        x > x0 - pad && x < x1 + pad && y > y0 - pad && y < y1 + pad
    }
    pub fn police(&self) -> bool {
        matches!(self.kind, VKind::Police | VKind::Swat | VKind::Truck)
    }

    /// BeamNG-style localized plastic deformation: shatters windscreens into
    /// flying glass shards, pops rubber tires (dropping ride height and speed),
    /// and crumples painted bodywork inward along the impact vector.
    pub fn deform(&mut self, wx: f32, wy: f32, r: f32, energy: f32, push: (f32, f32), w: &mut super::world::World) {
        let lx = wx - self.x;
        let ly = wy - (self.y - 1.0);
        let glass_r2 = (r * 1.65 + 4.0).powi(2);
        let dent_r2 = (r + 3.0).powi(2);
        let plen = (push.0 * push.0 + push.1 * push.1).sqrt().max(1.0);
        let dent_depth = (energy / 180.0).clamp(1.0, 5.0);
        let (dx_in, dy_in) = ((push.0 / plen * dent_depth).round() as i16, (push.1 / plen * dent_depth * 0.6).round() as i16);
        let mut popped_tire = false;
        let mut removed_glass = Vec::new();
        let mut chipped_paint = Vec::new();
        self.cells.retain_mut(|c| {
            let ddx = c.dx as f32 - lx;
            let ddy = c.dy as f32 - ly;
            let d2 = ddx * ddx + ddy * ddy;
            // Shatter window glass (keep roof lightbar cells 60/61 unless hit directly hard).
            if c.mat == Mat::Glass && c.shade != 60 && c.shade != 61 && d2 <= glass_r2 {
                removed_glass.push((self.x + c.dx as f32, self.y - 1.0 + c.dy as f32, c.shade));
                return false;
            }
            if d2 <= dent_r2 {
                if c.mat == Mat::Rubber && energy >= 60.0 {
                    popped_tire = true;
                    if d2 <= (r * 0.85).powi(2) {
                        return false;
                    }
                } else if c.mat != Mat::Steel {
                    let falloff = (1.0 - (d2 / dent_r2).sqrt()).clamp(0.2, 1.0);
                    c.dx = (c.dx + (dx_in as f32 * falloff).round() as i16).clamp(-(self.len as i16) / 2, (self.len as i16) / 2);
                    c.dy = (c.dy + (dy_in as f32 * falloff).round() as i16).clamp(-(self.height as i16), -1);
                    c.shade = c.shade.saturating_sub(10);
                    if energy > 320.0 && d2 < (r * 0.45).powi(2) {
                        chipped_paint.push((self.x + c.dx as f32, self.y - 1.0 + c.dy as f32, c.shade));
                        return false;
                    }
                }
            }
            true
        });
        for (gx, gy, sh) in removed_glass {
            let vx = push.0 * 0.25 + w.rng.range(-120.0, 120.0);
            let vy = push.1 * 0.2 - w.rng.range(40.0, 150.0);
            w.spawn(gx, gy, vx, vy, Mat::Shards, sh);
        }
        for (px, py, sh) in chipped_paint {
            let vx = -push.0 * 0.2 + w.rng.range(-140.0, 140.0);
            let vy = -w.rng.range(50.0, 180.0);
            w.spawn(px, py, vx, vy, Mat::Metal, sh);
        }
        if popped_tire && self.flat_tires < 2 {
            self.flat_tires += 1;
            self.cruise *= 0.45;
            self.speed = self.speed.min(self.cruise);
            // Drop chassis onto the rim.
            for c in self.cells.iter_mut() {
                if c.mat != Mat::Rubber && c.mat != Mat::Steel {
                    c.dy = (c.dy + 2).min(-1);
                }
            }
        }
    }
}

/// A wreck burning down to its explosion (follows the piece while it flies).
pub struct Wreck {
    pub h: rapier2d::prelude::RigidBodyHandle,
    pub x: f32,
    pub y: f32,
    pub burn: f32,
    pub police: bool,
    pub paint: Mat,
}

pub struct Heli {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub hp: f32,
    pub cool: f32,
    pub rotor: f32,
    pub cells: Vec<VCell>,
    /// Searchlight aim (cells).
    pub light: (f32, f32),
    pub leaving: bool,
}

pub const HELI_W: f32 = 150.0;
pub const HELI_H: f32 = 50.0;

impl Heli {
    pub fn contains(&self, x: f32, y: f32, pad: f32) -> bool {
        (x - self.x).abs() < HELI_W * 0.5 + pad && y > self.y - HELI_H * 0.5 - pad && y < self.y + HELI_H * 0.5 + pad
    }
}

fn paint_for(rng: &mut Rng) -> Mat {
    [Mat::PaintRed, Mat::PaintBlue, Mat::PaintWhite, Mat::PaintBlack, Mat::PaintSilver, Mat::PaintSilver, Mat::PaintWhite][rng.below(7) as usize]
}

/// Side-on sprite of a vehicle facing right, bottom centre at (0, 0).
pub fn sprite(kind: VKind, paint: Mat, rng: &mut Rng) -> (Vec<VCell>, f32, f32) {
    let (len, h, cab0, cab1, roof) = match kind {
        VKind::Hatch => (92i32, 36i32, -0.36f32, 0.18f32, 36i32),
        VKind::Saloon | VKind::Police => (110, 36, -0.22, 0.22, 36),
        VKind::Van | VKind::Swat => (124, 52, 0.12, 0.42, 52),
        VKind::Truck => (170, 74, 0.26, 0.5, 66),
        VKind::Bus => (262, 108, 0.0, 0.0, 108),
    };
    let mut out: Vec<VCell> = Vec::new();
    let mut put = |x: i32, y: i32, m: Mat, shade: u8| {
        if let Some(c) = out.iter_mut().find(|c| c.dx as i32 == x && c.dy as i32 == y) {
            c.mat = m;
            c.shade = shade;
        } else {
            out.push(VCell { dx: x as i16, dy: y as i16, mat: m, shade });
        }
    };
    let half = len / 2;
    let wr = if matches!(kind, VKind::Truck | VKind::Bus) { 12 } else { 9 };
    let sill = wr; // body bottom above the road
    let belt = match kind {
        VKind::Bus => roof,
        VKind::Van | VKind::Swat | VKind::Truck => h - 10,
        _ => (h as f32 * 0.55) as i32,
    };
    // Lower body with rounded ends.
    for x in -half..half {
        let edge = (half - x.abs()).min(6);
        let top = belt - (6 - edge).max(0) / 2;
        for y in sill..top {
            let shade = if y == top - 1 { 150 } else { 120 + (y % 3) as u8 * 4 };
            put(x, -y, paint, shade);
        }
    }
    // Cabin / box.
    let c0 = (cab0 * len as f32) as i32;
    let c1 = (cab1 * len as f32) as i32;
    match kind {
        VKind::Van | VKind::Swat => {
            // Box body behind the cab, cab at the front with a windscreen.
            for x in -half..c1 {
                for y in belt..roof {
                    put(x, -y, paint, 118);
                }
            }
            for x in c1..half - 4 {
                let slope = (x - c1) * (roof - belt) / (half - 4 - c1).max(1);
                for y in belt..roof - slope {
                    let glass = x > c1 + 2 && y > belt + 2 && y < roof - slope - 3;
                    put(x, -y, if glass { Mat::Glass } else { paint }, 124);
                }
            }
        }
        VKind::Truck => {
            // Canvas back over a flatbed, cab at the front.
            for x in -half..c0 {
                for y in sill + 8..roof {
                    let hoop = (x + half) % 30 < 2;
                    put(x, -y, if hoop { Mat::PaintGreen } else { Mat::Cloth }, if hoop { 100 } else { 110 + ((x / 6 + y / 6) % 2) as u8 * 8 });
                }
            }
            for x in c0..half {
                for y in belt..roof - 6 {
                    let glass = x > c0 + 26 && y > belt + 4 && y < roof - 12;
                    put(x, -y, if glass { Mat::Glass } else { paint }, 120);
                }
            }
        }
        VKind::Bus => {
            // Two decks of windows between pillars, a cream band between,
            // the windscreen and the door at the front, a destination blind.
            let decks = [(sill + 24, sill + 48), (sill + 62, roof - 8)];
            for x in -half + 4..half - 2 {
                for &(y0, y1) in &decks {
                    let pillar = (x + half) % 30 < 3;
                    for y in y0..y1 {
                        if !pillar {
                            put(x, -y, Mat::Glass, 126 + ((x + y) % 5) as u8);
                        }
                    }
                }
                for y in sill + 52..sill + 56 {
                    put(x, -y, Mat::PaintWhite, 150);
                }
            }
            for x in half - 22..half - 8 {
                for y in sill + 2..sill + 48 {
                    put(x, -y, if x == half - 15 { paint } else { Mat::Glass }, 120);
                }
            }
            for x in half - 30..half - 4 {
                for y in roof - 7..roof - 2 {
                    put(x, -y, Mat::PaintBlack, 60);
                }
            }
            for x in -half..half {
                put(x, -(roof - 1), paint, 100);
            }
        }
        _ => {
            // A glasshouse: pillars, windows, a sloped screen at the front.
            for x in c0..c1 {
                let t0 = (x - c0) as f32 / 6.0;
                let t1 = (c1 - x) as f32 / 12.0;
                let top = belt + ((roof - belt) as f32 * t0.min(t1).min(1.0)) as i32;
                for y in belt..top {
                    let pillar = (x - c0) < 3 || (c1 - x) < 3 || (x - (c0 + c1) / 2).abs() < 2 || y >= top - 2;
                    put(x, -y, if pillar { paint } else { Mat::Glass }, if pillar { 112 } else { 130 });
                }
            }
        }
    }
    // Wheels.
    for wx in [-(len as f32 * 0.32) as i32, (len as f32 * 0.32) as i32] {
        for dy in -wr..=wr {
            for dx in -wr..=wr {
                let d2 = dx * dx + dy * dy;
                if d2 <= wr * wr {
                    let hub = d2 <= (wr / 2) * (wr / 2);
                    put(wx + dx, -(wr + dy), if hub { Mat::Steel } else { Mat::Rubber }, if hub { 150 } else { 110 });
                }
            }
        }
        if kind == VKind::Truck {
            for dx in -wr..=wr {
                put(wx - wr * 2 - 4 + dx, -wr, Mat::Rubber, 100);
            }
        }
    }
    // Lights.
    for y in (belt - 6)..(belt - 2) {
        put(half - 1, -y, Mat::Glass, 200);
        put(half - 2, -y, Mat::Glass, 200);
        put(-half, -y, Mat::PaintRed, 160);
        put(-half + 1, -y, Mat::PaintRed, 160);
    }
    // Police: a Battenberg band and a light bar.
    if matches!(kind, VKind::Police | VKind::Swat) {
        for x in -half + 4..half - 4 {
            for y in sill + 4..belt - 4 {
                let check = ((x + half) / 8 + (y / 6)) % 2 == 0;
                put(x, -y, if check { Mat::PaintYellow } else { Mat::PaintBlue }, 130);
            }
        }
        let top = if kind == VKind::Swat { roof } else { roof };
        for x in -8..8 {
            for y in top..top + 3 {
                put(x, -y, Mat::Glass, if x < 0 { 60 } else { 61 });
            }
        }
    }
    let _ = rng;
    (out, len as f32, roof as f32 + 3.0)
}

pub fn heli_sprite() -> Vec<VCell> {
    let mut out = Vec::new();
    // Body: an egg with a long tail boom, skids.
    for x in -40i32..40 {
        for y in -18i32..18 {
            let e = (x as f32 / 40.0).powi(2) + (y as f32 / 18.0).powi(2);
            if e <= 1.0 {
                let glass = x > 12 && y < 4 && e > 0.25;
                out.push(VCell { dx: x as i16, dy: y as i16, mat: if glass { Mat::Glass } else if y > 6 { Mat::PaintYellow } else { Mat::PaintBlue }, shade: 120 });
            }
        }
    }
    for x in -75i32..-38 {
        let t = (-38 - x) as f32 / 37.0;
        let hh = (6.0 - t * 3.0) as i32;
        for y in -hh..hh.max(1) {
            out.push(VCell { dx: x as i16, dy: (y - 4) as i16, mat: Mat::PaintBlue, shade: 116 });
        }
    }
    for y in -18i32..-6 {
        out.push(VCell { dx: -74, dy: y as i16, mat: Mat::PaintBlue, shade: 110 });
        out.push(VCell { dx: -73, dy: y as i16, mat: Mat::PaintBlue, shade: 110 });
    }
    for x in -30i32..30 {
        out.push(VCell { dx: x as i16, dy: 24, mat: Mat::Steel, shade: 110 });
    }
    for x in [-18i16, 18] {
        for y in 17..24 {
            out.push(VCell { dx: x, dy: y, mat: Mat::Steel, shade: 100 });
        }
    }
    // Rotor mast.
    for y in -24i16..-17 {
        out.push(VCell { dx: 0, dy: y, mat: Mat::Steel, shade: 100 });
    }
    out
}

/// A car or bus you threw, in the air: it stays in the street's layer (in
/// front of the buildings) until it lands or hits something solid.
#[derive(Clone)]
pub struct Flying {
    pub car: Vehicle,
    pub vx: f32,
    pub vy: f32,
    /// People it has already hit.
    pub hit: Vec<u32>,
}

pub struct Vehicles {
    pub cars: Vec<Vehicle>,
    pub flying: Vec<Flying>,
    pub wrecks: Vec<Wreck>,
    pub heli: Option<Heli>,
    pub rng: Rng,
    next_id: u32,
    /// Cars of ordinary traffic to keep about.
    pub traffic: usize,
    /// Where people stand in the road this tick (game fills it): drivers
    /// brake for them as they do for you.
    pub in_road: Vec<f32>,
    /// Horns this tick (x, y).
    pub honks: Vec<(f32, f32)>,
}

impl Vehicles {
    pub fn new(seed: u64) -> Vehicles {
        Vehicles { cars: Vec::new(), flying: Vec::new(), wrecks: Vec::new(), heli: None, rng: Rng::new(seed ^ 0xCA25), next_id: 1, traffic: 3, in_road: Vec::new(), honks: Vec::new() }
    }

    pub fn spawn(&mut self, kind: VKind, x: f32, y: f32, dir: f32) -> u32 {
        let paint = match kind {
            VKind::Police | VKind::Swat => Mat::PaintWhite,
            VKind::Truck => Mat::PaintGreen,
            VKind::Bus => Mat::PaintRed,
            VKind::Van => [Mat::PaintWhite, Mat::PaintSilver, Mat::PaintBlue][self.rng.below(3) as usize],
            _ => paint_for(&mut self.rng),
        };
        let (mut cells, len, height) = sprite(kind, paint, &mut self.rng);
        if dir < 0.0 {
            for c in cells.iter_mut() {
                c.dx = -c.dx;
            }
        }
        let id = self.next_id;
        self.next_id += 1;
        let cruise = match kind {
            VKind::Police | VKind::Swat => 420.0,
            VKind::Truck => 300.0,
            VKind::Bus => 160.0,
            _ => 200.0 + self.rng.range(0.0, 80.0),
        };
        self.cars.push(Vehicle {
            id,
            kind,
            x,
            y,
            dir,
            speed: cruise,
            cruise,
            cells,
            len,
            height,
            siren: matches!(kind, VKind::Police | VKind::Swat | VKind::Truck),
            goal: None,
            crew: 0,
            crew_role: Role::Police,
            arrived: false,
            hp: 1600.0,
            parked_t: 0.0,
            horn_t: 0.0,
            flat_tires: 0,
            paint,
        });
        id
    }

    /// Drive: keep a few cars of traffic about, brake for what's ahead
    /// (you, other cars), park the response at its goal. Returns people
    /// it ran into this tick: (x, y, speed, dir).
    pub fn step(&mut self, player: (f32, f32), ground: f32, world_w: f32) -> Vec<(u32, f32)> {
        // Keep traffic.
        let civ = self.cars.iter().filter(|c| c.goal.is_none() && !c.police()).count();
        if civ < self.traffic && self.rng.chance(0.01) {
            let side = if self.rng.coin() { 1.0 } else { -1.0 };
            let x = (player.0 + side * self.rng.range(700.0, 900.0)).clamp(60.0, world_w - 60.0);
            if (x - player.0).abs() > 500.0 {
                let kind = [VKind::Hatch, VKind::Saloon, VKind::Saloon, VKind::Van, VKind::Hatch, VKind::Saloon, VKind::Bus][self.rng.below(7) as usize];
                self.spawn(kind, x, ground, -side);
            }
        }
        let mut arrived = Vec::new();
        let n = self.cars.len();
        for i in 0..n {
            let (x, dir) = (self.cars[i].x, self.cars[i].dir);
            let half = self.cars[i].len * 0.5;
            // What's ahead: another car in the same direction, or you.
            let mut gap = f32::MAX;
            for j in 0..n {
                if i != j && self.cars[j].dir == dir {
                    let d = (self.cars[j].x - x) * dir;
                    if d > 0.0 {
                        gap = gap.min(d - half - self.cars[j].len * 0.5);
                    }
                }
            }
            let (px, py) = player;
            if (py - ground).abs() < 60.0 {
                let d = (px - x) * dir - half;
                if d > -10.0 {
                    gap = gap.min(d);
                }
            }
            // Someone in the road ahead: brake, and lean on the horn.
            let mut person = f32::MAX;
            for &qx in &self.in_road {
                let d = (qx - x) * dir - half;
                if d > -6.0 {
                    person = person.min(d);
                }
            }
            gap = gap.min(person);
            let c = &mut self.cars[i];
            c.horn_t = (c.horn_t - DT).max(0.0);
            if person < 170.0 && c.horn_t <= 0.0 && c.goal.is_none() {
                c.horn_t = 1.6;
                self.honks.push((c.x + c.dir * half, c.y - c.height * 0.5));
            }
            let mut want = c.cruise;
            if gap < 60.0 {
                want = 0.0;
            } else if gap < 160.0 {
                want = c.cruise * ((gap - 60.0) / 100.0);
            }
            if let Some(g) = c.goal {
                let d = (g - c.x) * c.dir;
                if d < 10.0 || c.arrived {
                    want = 0.0;
                    if !c.arrived && c.speed < 20.0 {
                        c.arrived = true;
                        arrived.push((c.id, c.x));
                    }
                } else if d < 200.0 {
                    want = want.min(d * 2.0);
                }
            }
            let a = if want < c.speed { 900.0 } else { 260.0 };
            if (want - c.speed).abs() < a * DT {
                c.speed = want;
            } else {
                c.speed += a * DT * (want - c.speed).signum();
            }
            c.x += c.dir * c.speed * DT;
            if c.arrived {
                c.parked_t += DT;
            }
        }
        // Gone past the far end or far from you.
        self.cars.retain(|c| {
            let far = (c.x - player.0).abs() > 1400.0 || c.x < -200.0 || c.x > world_w + 200.0;
            !(far && (c.goal.is_none() || c.arrived && c.parked_t > 120.0))
        });
        arrived
    }

    pub fn remove(&mut self, id: u32) -> Option<Vehicle> {
        let i = self.cars.iter().position(|c| c.id == id)?;
        Some(self.cars.swap_remove(i))
    }

    pub fn car_at(&self, x: f32, y: f32, pad: f32) -> Option<u32> {
        self.cars.iter().find(|c| c.contains(x, y, pad)).map(|c| c.id)
    }

    /// The helicopter flies to a spot above and to the side of where it
    /// thinks you are; its light swings onto you.
    pub fn step_heli(&mut self, target: (f32, f32), ground: f32) {
        let Some(h) = self.heli.as_mut() else { return };
        h.rotor += DT * 40.0;
        h.cool -= DT;
        let side = if h.x < target.0 { -1.0 } else { 1.0 };
        let (gx, gy) = if h.leaving { (h.x + side * 2000.0, ground - 600.0) } else { (target.0 + side * 160.0, (ground - 330.0).min(target.1 - 200.0)) };
        let (dx, dy) = (gx - h.x, gy - h.y);
        h.vx += (dx * 1.2 - h.vx * 1.6) * DT;
        h.vy += (dy * 1.2 - h.vy * 1.6) * DT;
        h.x += h.vx * DT;
        h.y += h.vy * DT;
        h.light.0 += (target.0 - h.light.0) * DT * 2.5;
        h.light.1 += (target.1 - h.light.1) * DT * 2.5;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sprites_have_wheels_glass_and_paint() {
        let mut r = Rng::new(1);
        for k in [VKind::Hatch, VKind::Saloon, VKind::Van, VKind::Police, VKind::Swat, VKind::Truck, VKind::Bus] {
            let (cells, len, h) = sprite(k, Mat::PaintRed, &mut r);
            assert!(cells.iter().any(|c| c.mat == Mat::Rubber), "{k:?} wheels");
            assert!(cells.iter().any(|c| c.mat == Mat::Glass), "{k:?} glass");
            assert!(cells.iter().all(|c| (c.dx as f32).abs() <= len && -(c.dy as f32) <= h + 2.0 && c.dy <= 1));
        }
    }

    #[test]
    fn drivers_brake_and_honk_for_someone_in_the_road() {
        let mut v = Vehicles::new(1);
        v.traffic = 0;
        let id = v.spawn(VKind::Saloon, 100.0, 600.0, 1.0);
        let mut honked = false;
        for _ in 0..240 {
            v.in_road = vec![500.0];
            v.step((1000.0, 100.0), 600.0, 3000.0);
            honked |= !v.honks.is_empty();
            v.honks.clear();
        }
        let c = v.cars.iter().find(|c| c.id == id).unwrap();
        assert!(c.x + c.len * 0.5 < 500.0, "stopped short (x {})", c.x);
        assert!(honked, "and leaned on the horn");
    }

    #[test]
    fn traffic_brakes_for_you_and_the_response_parks() {
        let mut v = Vehicles::new(1);
        v.traffic = 0;
        let id = v.spawn(VKind::Saloon, 100.0, 600.0, 1.0);
        for _ in 0..240 {
            v.step((400.0, 600.0), 600.0, 3000.0);
        }
        let c = v.cars.iter().find(|c| c.id == id).unwrap();
        assert!(c.x + c.len * 0.5 < 400.0 && c.x > 200.0, "stopped short of you (x {})", c.x);
        let p = v.spawn(VKind::Police, 1200.0, 600.0, -1.0);
        v.cars.last_mut().unwrap().goal = Some(800.0);
        let mut got = false;
        for _ in 0..600 {
            got |= v.step((400.0, 600.0), 600.0, 3000.0).iter().any(|(i, _)| *i == p);
        }
        assert!(got, "the police car arrived");
        let c = v.cars.iter().find(|c| c.id == p).unwrap();
        assert!((c.x - 800.0).abs() < 60.0, "parked at its goal (x {})", c.x);
    }
}
