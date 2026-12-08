//! You: a Jeimubian explorer in a borrowed body far stronger than it looks.
//! A box that collides with the grid (solids and piled rubble), walks with
//! step-up, jumps on press, flies (double-tap jump), punches where you aim
//! (hold for a haymaker), slams down from the air (crater), and at speed
//! smashes through whatever it hits instead of stopping.

use super::material::{Kind, Mat};
use super::world::{World, DT, GRAVITY};

pub const W: i32 = 14;
/// The sound barrier in cells/s (~343 m/s is out of reach; this is the game's).
pub const SONIC_MPS: f32 = 1150.0;
pub const H: i32 = 46;

#[derive(Clone, Copy, Default, Debug)]
pub struct Input {
    /// -1..1
    pub move_x: f32,
    /// -1..1 (up is -1), flight and climbing.
    pub move_y: f32,
    pub jump: bool,
    pub down: bool,
    pub punch: bool,
    pub boost: bool,
    /// Aim direction (any length) from the chest.
    pub aim: (f32, f32),
    /// RMB: grab / let go. E (held): use (harvest the one you hold).
    pub grab: bool,
    pub use_: bool,
    /// V / Alt: dodge.
    pub dodge: bool,
    /// A number key pressed this tick: 1..9, 10 for 0 (0 = none).
    pub power: u8,
    /// T: time bend on/off.
    pub bend: bool,
    /// H pressed this tick: the disguise on or off.
    pub disguise: bool,
}

/// Tallest thing you walk up without jumping (cells); a ledge corner you're
/// nudged over mid-air; the landing speed that cracks the ground (a fall of
/// several storeys; ordinary jumps and drops never do).
pub const STEP_UP: f32 = 12.0;
pub const CORNER: f32 = 7.0;
pub const FALL_CRACK: f32 = 1000.0;

#[derive(Clone, Debug)]
pub struct Tuning {
    pub walk: f32,
    pub accel: f32,
    pub jump: f32,
    pub fly_accel: f32,
    pub fly_top: f32,
    pub boost_top: f32,
    pub punch_j: f32,
    pub haymaker_j: f32,
    pub haymaker_s: f32,
    pub ram_min: f32,
    /// Shift on the ground: a deliberate charge, fast enough to smash through.
    pub sprint: f32,
    /// Forgiveness: jump a moment after leaving a ledge, or a moment before landing.
    pub coyote_s: f32,
    pub buffer_s: f32,
    pub slam_speed: f32,
    /// Health back per second, after this many quiet seconds.
    pub regen: f32,
    pub regen_delay: f32,
    /// Dodge: invulnerable seconds, cooldown.
    pub iframe_s: f32,
    pub dodge_cd_s: f32,
    /// The Sound Barrier skill: breaking it while boosting booms.
    pub sonic: bool,
}

impl Default for Tuning {
    fn default() -> Tuning {
        Tuning {
            walk: 190.0,       // 7.6 m/s
            accel: 2400.0,
            jump: 330.0,       // ~2.2 m hop
            fly_accel: 1600.0,
            fly_top: 520.0,    // 21 m/s
            boost_top: 1100.0, // 44 m/s
            punch_j: 260.0,
            haymaker_j: 1600.0,
            haymaker_s: 0.6,
            ram_min: 420.0,
            sprint: 560.0,     // 22 m/s: past ram speed, so a charge breaks things
            coyote_s: 0.1,
            buffer_s: 0.13,
            slam_speed: 900.0,
            regen: 8.0,
            regen_delay: 4.0,
            iframe_s: 0.3,
            dodge_cd_s: 0.45,
            sonic: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Punch { x: f32, y: f32, energy: f32, broke: usize },
    Ram { x: f32, y: f32, broke: usize },
    Slam { x: f32, y: f32, speed: f32, broke: usize },
    SonicBoom { x: f32, y: f32 },
    Fly(bool),
    Hurt(f32),
    Evaded,
    Dodge,
    Leap(f32),
}

pub struct Player {
    /// Feet centre (cells).
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub on_ground: bool,
    pub flying: bool,
    pub slamming: bool,
    pub boosting: bool,
    pub facing: f32,
    pub aim: (f32, f32),
    /// Seconds the punch has been held (haymaker charge).
    pub charge: f32,
    pub punch_t: f32,
    pub t: Tuning,
    last_jump: bool,
    /// Seconds since last on the ground; seconds since jump was pressed.
    air_t: f32,
    buffer_t: f32,
    /// Jump held this tick (lets you burst out when buried).
    burst: bool,
    last_down: bool,
    last_punch: bool,
    jump_tap_t: f32,
    pub events: Vec<Event>,
    pub health: f32,
    pub max_health: f32,
    /// Seconds since you were last hurt (regeneration waits).
    pub hurt_t: f32,
    /// Dodge: dash time left, i-frames left, cooldown.
    pub dodge_t: f32,
    pub iframes: f32,
    pub dodge_cd: f32,
    /// Crouch held on the ground charges a leap (0..1).
    pub leap: f32,
    pub down: bool,
    /// Damage taken scales by this (perks).
    pub damage_k: f32,
    /// Knock-back you take scales by this (Bulwark's perk).
    pub poise: f32,
    /// How squashed you are from the last landing (0..1, decays; drawn only).
    pub land_k: f32,
    /// You're held by something (a rival): no movement of your own.
    pub carried: bool,
    pub sonic_cd: f32,
    was_supersonic: bool,
    last_dodge: bool,
}

impl Player {
    /// Take damage unless you're dodging through it. Returns what landed.
    pub fn take_damage(&mut self, amount: f32) -> f32 {
        if self.iframes > 0.0 || self.down {
            self.events.push(Event::Evaded);
            return 0.0;
        }
        let a = amount * self.damage_k;
        self.health -= a;
        self.hurt_t = 0.0;
        self.events.push(Event::Hurt(a));
        if self.health <= 0.0 {
            self.health = 0.0;
            self.down = true;
            self.flying = false;
        }
        a
    }

    pub fn dodging(&self) -> bool {
        self.iframes > 0.0
    }

    pub fn new(x: f32, y: f32) -> Player {
        Player {
            x,
            y,
            vx: 0.0,
            vy: 0.0,
            on_ground: false,
            flying: false,
            slamming: false,
            boosting: false,
            facing: 1.0,
            aim: (1.0, 0.0),
            charge: 0.0,
            punch_t: 9.0,
            t: Tuning::default(),
            last_jump: false,
            land_k: 0.0,
            air_t: 0.0,
            buffer_t: 9.0,
            burst: false,
            last_down: false,
            last_punch: false,
            jump_tap_t: 9.0,
            events: Vec::new(),
            health: 100.0,
            max_health: 100.0,
            hurt_t: 9.0,
            dodge_t: 0.0,
            iframes: 0.0,
            dodge_cd: 0.0,
            leap: 0.0,
            down: false,
            damage_k: 1.0,
            poise: 1.0,
            carried: false,
            sonic_cd: 0.0,
            was_supersonic: false,
            last_dodge: false,
        }
    }

    pub fn chest(&self) -> (f32, f32) {
        (self.x, self.y - H as f32 * 0.7)
    }

    fn blocks(m: Mat) -> bool {
        matches!(m.kind(), Kind::Solid | Kind::Powder)
    }

    /// Is the box with feet at (x, y) overlapping anything solid?
    fn hits(&self, w: &World, x: f32, y: f32) -> bool {
        // At ram speed loose rubble doesn't stop you: you plough through it.
        let fast = self.vx.abs().max(self.vy.abs()) > self.t.ram_min || (self.flying && self.boosting);
        let x0 = (x - W as f32 * 0.5).floor() as i32;
        let x1 = (x + W as f32 * 0.5).ceil() as i32;
        let y0 = (y - H as f32).floor() as i32;
        let y1 = y.ceil() as i32;
        for yy in y0..y1 {
            for xx in x0..x1 {
                let m = w.get(xx, yy);
                // Furniture, lamp posts and signs stand in front: you pass them like everyone else.
                if Self::blocks(m) && !(fast && m.kind() == Kind::Powder) && !w.is_prop(xx, yy) {
                    return true;
                }
            }
        }
        false
    }

    pub fn step(&mut self, w: &mut World, inp: &Input) {
        self.land_k = (self.land_k - DT * 5.0).max(0.0);
        self.events.clear();
        // Health comes back after a quiet spell.
        self.hurt_t += DT;
        if self.hurt_t > self.t.regen_delay && !self.down {
            self.health = (self.health + self.t.regen * DT).min(self.max_health);
        }
        self.iframes = (self.iframes - DT).max(0.0);
        self.dodge_cd = (self.dodge_cd - DT).max(0.0);
        self.sonic_cd = (self.sonic_cd - DT).max(0.0);
        if self.down || self.carried {
            self.last_jump = inp.jump;
            self.last_down = inp.down;
            self.last_punch = inp.punch;
            self.last_dodge = inp.dodge;
            if self.down {
                // Fall where you are.
                self.vx *= 0.9;
                self.vy += GRAVITY * DT;
                self.move_and_smash(w);
            }
            return;
        }
        // Dodge: a dash along the move keys (back with none), invulnerable a moment.
        if inp.dodge && !self.last_dodge && self.dodge_cd <= 0.0 {
            let dir = if inp.move_x.abs() > 0.1 || inp.move_y.abs() > 0.1 {
                let l = (inp.move_x * inp.move_x + inp.move_y * inp.move_y).sqrt();
                (inp.move_x / l, inp.move_y / l)
            } else {
                (-self.facing, 0.0)
            };
            self.vx = dir.0 * 620.0;
            self.vy = if self.flying { dir.1 * 620.0 } else { self.vy.min(-60.0) };
            self.dodge_t = 0.16;
            self.iframes = self.t.iframe_s;
            self.dodge_cd = self.t.dodge_cd_s;
            self.events.push(Event::Dodge);
        }
        self.last_dodge = inp.dodge;
        if self.dodge_t > 0.0 {
            self.dodge_t -= DT;
            if !self.flying {
                self.vy += GRAVITY * DT;
            }
            self.move_and_smash(w);
            self.last_jump = inp.jump;
            self.last_down = inp.down;
            return;
        }
        // Crouch on the ground charges a leap; jump lets it go along your aim.
        if self.on_ground && !self.flying && inp.down {
            self.leap = (self.leap + DT / 0.9).min(1.0);
        }
        let jump_pressed = inp.jump && !self.last_jump;
        let down_pressed = inp.down && !self.last_down;
        self.burst = inp.jump;
        self.air_t = if self.on_ground { 0.0 } else { self.air_t + DT };
        self.buffer_t = if jump_pressed { 0.0 } else { self.buffer_t + DT };
        // Grounded enough to jump: on it, or only just off a ledge.
        let footing = !self.flying && self.air_t <= self.t.coyote_s;
        self.jump_tap_t += DT;
        self.punch_t += DT;
        let al = (inp.aim.0 * inp.aim.0 + inp.aim.1 * inp.aim.1).sqrt();
        if al > 0.01 {
            self.aim = (inp.aim.0 / al, inp.aim.1 / al);
        }
        if inp.move_x.abs() > 0.1 {
            self.facing = inp.move_x.signum();
        } else if self.aim.0.abs() > 0.2 {
            self.facing = self.aim.0.signum();
        }
        // Double-tap jump toggles flight.
        if jump_pressed {
            if self.jump_tap_t < 0.28 && !self.on_ground {
                self.flying = !self.flying;
                self.slamming = false;
                self.events.push(Event::Fly(self.flying));
            } else if self.on_ground && self.leap > 0.2 {
                let k = self.leap;
                let (ax, ay) = (self.aim.0, self.aim.1.min(-0.25));
                let l = (ax * ax + ay * ay).sqrt();
                let sp = self.t.jump * (1.4 + 2.6 * k);
                self.vx = ax / l * sp;
                self.vy = ay / l * sp;
                self.events.push(Event::Leap(k));
                self.leap = 0.0;
            } else if footing && self.vy >= -1.0 {
                self.vy = -self.t.jump;
                self.air_t = 1.0;
                self.buffer_t = 9.0;
            }
            self.jump_tap_t = 0.0;
        } else if self.on_ground && !self.flying && self.buffer_t <= self.t.buffer_s && inp.jump {
            // Pressed just before landing: jump on the landing tick.
            self.vy = -self.t.jump;
            self.air_t = 1.0;
            self.buffer_t = 9.0;
        }
        self.boosting = inp.boost;
        if self.flying {
            let top = if inp.boost { self.t.boost_top } else { self.t.fly_top };
            let (mx, my) = (inp.move_x, inp.move_y + if inp.jump { -1.0 } else { 0.0 });
            self.vx += mx * self.t.fly_accel * DT * if inp.boost { 1.8 } else { 1.0 };
            self.vy += my.clamp(-1.0, 1.0) * self.t.fly_accel * DT * if inp.boost { 1.8 } else { 1.0 };
            // Drag: quadratic so top speed is a soft wall; let go and you stop hard.
            let sp = (self.vx * self.vx + self.vy * self.vy).sqrt();
            let supersonic = self.t.sonic && inp.boost && sp > SONIC_MPS;
            if supersonic && !self.was_supersonic && self.sonic_cd <= 0.0 {
                self.sonic_cd = 2.2;
                let (cx, cy) = self.chest();
                self.events.push(Event::SonicBoom { x: cx, y: cy });
            }
            self.was_supersonic = supersonic;
            if sp > top {
                let k = (top / sp).max(0.96);
                self.vx *= k;
                self.vy *= k;
            }
            if mx.abs() < 0.1 {
                self.vx *= 0.9;
            }
            if my.abs() < 0.1 {
                self.vy *= 0.9;
            }
            if down_pressed && inp.boost {
                // A dive into a slam.
                self.flying = false;
                self.slamming = true;
                self.vy = self.t.slam_speed;
            }
        } else {
            self.was_supersonic = false;
            if !inp.down {
                self.leap = 0.0;
            }
            let top = if inp.boost && self.on_ground { self.t.sprint } else { self.t.walk };
            let target = inp.move_x * top * if self.leap > 0.0 { 0.2 } else { 1.0 };
            let a = self.t.accel * DT * if self.on_ground { 1.0 } else { 0.45 };
            if !self.on_ground && inp.move_x.abs() < 0.1 {
                // No air brake: a leap or a throw-back carries.
                self.vx *= 0.998;
            } else if !self.on_ground && self.vx.abs() > self.t.walk && self.vx.signum() == inp.move_x.signum() {
                // Faster than you could run: keep it.
            } else if (target - self.vx).abs() <= a {
                self.vx = target;
            } else {
                self.vx += a * (target - self.vx).signum();
            }
            self.vy += GRAVITY * DT * 1.6; // heavier than the world: snappy, not floaty
            if down_pressed && !self.on_ground && !self.slamming {
                self.slamming = true;
                self.vy = self.vy.max(self.t.slam_speed * 0.7);
            }
            if self.slamming {
                self.vy += GRAVITY * DT * 2.0;
            }
        }
        self.move_and_smash(w);
        self.punch(w, inp);
        self.last_jump = inp.jump;
        self.last_down = inp.down;
        self.last_punch = inp.punch;
    }

    fn move_and_smash(&mut self, w: &mut World) {
        // Overlapping something (debris fell on you, a sill caught a
        // shoulder): slip out to the nearest free spot. Only when there is
        // none, and you press jump, do you burst out.
        if self.hits(w, self.x, self.y) {
            if let Some((nx, ny)) = self.free_spot(w) {
                self.x = nx;
                self.y = ny;
            } else if self.burst {
                let (cx, cy) = self.chest();
                let broke = w.damage(cx, cy, H as f32 * 0.7, 900.0, (0.0, -200.0));
                if broke > 0 {
                    self.events.push(Event::Ram { x: cx, y: cy, broke });
                }
            }
        }
        let speed_before = (self.vx * self.vx + self.vy * self.vy).sqrt();
        let dx = self.vx * DT;
        let dy = self.vy * DT;
        let steps = dx.abs().max(dy.abs()).ceil().max(1.0) as i32;
        let (sx, sy) = (dx / steps as f32, dy / steps as f32);
        let was_ground = self.on_ground;
        self.on_ground = false;
        for _ in 0..steps {
            // Horizontal.
            if sx != 0.0 {
                let nx = self.x + sx;
                if !self.hits(w, nx, self.y) {
                    self.x = nx;
                } else if (was_ground || self.on_ground || self.air_t <= self.t.coyote_s) && !self.flying && !self.hits(w, nx, self.y - STEP_UP) {
                    // Step up onto rubble, kerbs, stairs (the smallest step that clears).
                    let mut up = 1.0;
                    while self.hits(w, nx, self.y - up) {
                        up += 1.0;
                    }
                    self.x = nx;
                    self.y -= up;
                } else if !self.flying && !(was_ground || self.on_ground) && self.vy > -60.0 && (1..=CORNER as i32).any(|k| !self.hits(w, nx, self.y - k as f32)) {
                    // Clipped a ledge's corner mid-air: pop up onto it.
                    let k = (1..=CORNER as i32).find(|&k| !self.hits(w, nx, self.y - k as f32)).unwrap();
                    self.x = nx;
                    self.y -= k as f32;
                } else if self.vx.abs() > self.t.ram_min || (self.flying && self.boosting) {
                    // Through it (boosting in flight drives through even from a standstill).
                    let (cx, cy) = (nx + sx.signum() * W as f32 * 0.5, self.y - H as f32 * 0.5);
                    let e = self.vx.abs().max(self.t.ram_min) * 2.5;
                    // The whole body hits: feet, middle and head.
                    let mut broke = 0;
                    for k in [0.12f32, 0.5, 0.85] {
                        broke += w.damage(cx, self.y - H as f32 * k, W as f32 * 1.1, e, (self.vx * 1.3, -60.0));
                    }
                    let _ = cy;
                    let drag = (1.0 - (broke as f32 * 0.0016)).clamp(0.86, 0.996);
                    self.vx *= if broke > 0 { drag } else { 0.0 };
                    self.events.push(Event::Ram { x: cx, y: cy, broke });
                    if !self.hits(w, nx, self.y) {
                        self.x = nx;
                    }
                } else {
                    self.vx = 0.0;
                }
            }
            // Vertical.
            if sy != 0.0 {
                let ny = self.y + sy;
                if !self.hits(w, self.x, ny) {
                    self.y = ny;
                } else if sy > 0.0 {
                    if self.slamming {
                        self.slam(w, speed_before);
                    } else if self.vy > FALL_CRACK {
                        // Only a really long fall cracks what you land on.
                        let broke = w.damage(self.x, self.y + 2.0, 12.0, self.vy * 0.8, (0.0, -100.0));
                        self.events.push(Event::Slam { x: self.x, y: self.y, speed: self.vy, broke });
                    }
                    if self.flying {
                        // Touching down ends flight.
                        self.flying = false;
                        self.events.push(Event::Fly(false));
                    }
                    // A landing's squash, by how hard (drawn only).
                    if !self.on_ground {
                        self.land_k = self.land_k.max(((self.vy - 150.0) / 700.0).clamp(0.0, 1.0));
                    }
                    self.vy = 0.0;
                    self.on_ground = true;
                } else if self.vy < -self.t.ram_min {
                    // Up through a ceiling.
                    let broke = w.damage(self.x, self.y - H as f32 - 2.0, W as f32 * 1.4, -self.vy * 1.6, (0.0, self.vy * 0.6));
                    self.events.push(Event::Ram { x: self.x, y: self.y - H as f32, broke });
                    let drag = (1.0 - (broke as f32 * 0.002)).clamp(0.84, 0.995);
                    self.vy *= if broke > 0 { drag } else { 0.0 };
                } else if let Some(d) = [1.0f32, -1.0, 2.0, -2.0, 3.0, -3.0, 4.0, -4.0, 5.0, -5.0].into_iter().find(|&d| !self.hits(w, self.x + d, ny)) {
                    // Bumped a ceiling's corner: slide round it and keep rising.
                    self.x += d;
                    self.y = ny;
                } else {
                    self.vy = 0.0;
                }
            }
        }
        if !self.on_ground && self.vy >= 0.0 && self.hits(w, self.x, self.y + 1.0) {
            self.land_k = self.land_k.max(((self.vy - 150.0) / 700.0).clamp(0.0, 1.0));
            self.on_ground = true;
        }
    }

    /// The nearest place the body fits: up first (out of rubble), then to the sides.
    fn free_spot(&self, w: &World) -> Option<(f32, f32)> {
        // The nearest spot by distance moved (rising counts a little less:
        // standing on what you were in beats being pushed sideways off it).
        let mut best: Option<(f32, f32, f32)> = None;
        for up in 0..=16i32 {
            for side in -14i32..=14 {
                if up == 0 && side == 0 {
                    continue;
                }
                let cost = up as f32 * 0.8 + side.abs() as f32;
                if best.map(|b| cost >= b.2).unwrap_or(false) {
                    continue;
                }
                let (x, y) = (self.x + side as f32, self.y - up as f32);
                if !self.hits(w, x, y) {
                    best = Some((x, y, cost));
                }
            }
        }
        best.map(|b| (b.0, b.1))
    }

    fn slam(&mut self, w: &mut World, speed: f32) {
        self.slamming = false;
        let k = (speed / self.t.slam_speed).clamp(0.5, 2.5);
        let r = 18.0 + 22.0 * k;
        let broke = w.damage(self.x, self.y + 4.0, r, 260.0 * k * k, (0.0, -300.0 * k));
        // Loose stuff nearby is thrown up by the shock.
        w.damage(self.x, self.y - 10.0, r * 1.6, 30.0 * k, (0.0, -200.0 * k));
        self.events.push(Event::Slam { x: self.x, y: self.y, speed, broke });
    }

    fn punch(&mut self, w: &mut World, inp: &Input) {
        if inp.punch {
            self.charge += DT;
        }
        let released = !inp.punch && self.last_punch;
        if !released || self.punch_t < 0.18 {
            if !inp.punch {
                self.charge = 0.0;
            }
            return;
        }
        let heavy = self.charge >= self.t.haymaker_s;
        self.charge = 0.0;
        self.punch_t = 0.0;
        let (cx, cy) = self.chest();
        let reach = if heavy { 20.0 } else { 16.0 };
        let (fx, fy) = (cx + self.aim.0 * reach, cy + self.aim.1 * reach);
        let (energy, radius, push) = if heavy { (self.t.haymaker_j, 16.0, 700.0) } else { (self.t.punch_j, 7.0, 300.0) };
        let broke = w.damage(fx, fy, radius, energy, (self.aim.0 * push, self.aim.1 * push - 40.0));
        // A haymaker carries on into what's behind the hole.
        if heavy {
            w.damage(fx + self.aim.0 * 14.0, fy + self.aim.1 * 14.0, radius * 0.8, energy * 0.5, (self.aim.0 * push, self.aim.1 * push));
        }
        self.events.push(Event::Punch { x: fx, y: fy, energy, broke });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room() -> World {
        let mut w = World::new(400, 200, 4);
        for x in 0..400 {
            for y in 180..200 {
                w.set(x, y, Mat::Concrete);
            }
        }
        // A brick wall at x 200..210.
        for x in 200..210 {
            for y in 100..180 {
                w.set(x, y, Mat::Brick);
            }
        }
        w
    }

    fn run(p: &mut Player, w: &mut World, inp: Input, n: usize) {
        for _ in 0..n {
            p.step(w, &inp);
            w.step();
        }
    }

    #[test]
    fn walks_and_is_stopped_by_a_wall() {
        let mut w = room();
        let mut p = Player::new(100.0, 179.0);
        run(&mut p, &mut w, Input::default(), 10);
        assert!(p.on_ground);
        run(&mut p, &mut w, Input { move_x: 1.0, ..Default::default() }, 120);
        assert!(p.x < 200.0 && p.x > 180.0, "against the wall ({})", p.x);
        assert!(w.count(Mat::Brick) == 800, "walking doesn't break it");
    }

    #[test]
    fn jump_fires_on_press() {
        let mut w = room();
        let mut p = Player::new(100.0, 179.0);
        run(&mut p, &mut w, Input::default(), 5);
        p.step(&mut w, &Input { jump: true, ..Default::default() });
        assert!(p.vy < 0.0, "up on the press, not the release");
    }

    #[test]
    fn a_haymaker_breaks_brick_a_jab_doesnt_much() {
        let mut w = room();
        let mut p = Player::new(185.0, 179.0);
        run(&mut p, &mut w, Input::default(), 5);
        let aim = Input { aim: (1.0, 0.0), ..Default::default() };
        let jab = Input { punch: true, ..aim };
        run(&mut p, &mut w, jab, 3);
        run(&mut p, &mut w, aim, 15);
        let after_jab = 800 - w.count(Mat::Brick);
        run(&mut p, &mut w, jab, 50);
        run(&mut p, &mut w, aim, 2);
        let after_hay = 800 - w.count(Mat::Brick);
        assert!(after_jab < 110, "a jab chips ({after_jab})");
        assert!(after_hay > after_jab + 120, "a haymaker holes it ({after_hay})");
    }

    #[test]
    fn flying_fast_smashes_through() {
        let mut w = room();
        for x in 200..210 {
            for y in 20..100 {
                w.set(x, y, Mat::Brick);
            }
        }
        let mut p = Player::new(60.0, 179.0);
        run(&mut p, &mut w, Input::default(), 5);
        // Double tap: up, then in the air again.
        run(&mut p, &mut w, Input { jump: true, ..Default::default() }, 1);
        run(&mut p, &mut w, Input::default(), 4);
        run(&mut p, &mut w, Input { jump: true, ..Default::default() }, 1);
        assert!(p.flying, "double tap flies");
        run(&mut p, &mut w, Input { move_x: 1.0, boost: true, ..Default::default() }, 60);
        assert!(p.x > 215.0, "through the wall ({})", p.x);
        assert!(w.count(Mat::Brick) < 1600 - 200, "a hole the size of you ({} broke, y {})", 1600 - w.count(Mat::Brick), p.y);
    }

    #[test]
    fn a_slam_makes_a_crater() {
        let mut w = room();
        let mut p = Player::new(100.0, 60.0);
        let before = w.count(Mat::Concrete);
        run(&mut p, &mut w, Input::default(), 3);
        run(&mut p, &mut w, Input { down: true, ..Default::default() }, 1);
        assert!(p.slamming);
        run(&mut p, &mut w, Input::default(), 60);
        assert!(w.count(Mat::Concrete) < before - 100, "a crater ({} cells)", before - w.count(Mat::Concrete));
    }

    #[test]
    fn walks_up_a_kerb_without_jumping() {
        let mut w = room();
        // A 10-cell step at x 120.
        for x in 120..400 {
            for y in 170..180 {
                w.set(x, y, Mat::Concrete);
            }
        }
        let mut p = Player::new(60.0, 179.0);
        run(&mut p, &mut w, Input { move_x: 1.0, ..Default::default() }, 50);
        assert!(p.x > 140.0 && p.y < 172.0, "up the step ({}, {})", p.x, p.y);
    }

    #[test]
    fn clipping_a_ledge_mid_air_pops_you_onto_it() {
        let mut w = room();
        // A ledge whose top is 30 cells up at x 150..400: jump at it from short.
        for x in 150..400 {
            for y in 150..180 {
                w.set(x, y, Mat::Concrete);
            }
        }
        let mut p = Player::new(110.0, 179.0);
        run(&mut p, &mut w, Input { move_x: 1.0, ..Default::default() }, 8);
        p.step(&mut w, &Input { move_x: 1.0, jump: true, ..Default::default() });
        run(&mut p, &mut w, Input { move_x: 1.0, ..Default::default() }, 70);
        assert!(p.x > 160.0 && p.y <= 150.0, "on the ledge ({}, {})", p.x, p.y);
    }

    #[test]
    fn a_hard_landing_squashes_a_hop_barely_does() {
        let mut w = room();
        let mut p = Player::new(100.0, 179.0);
        p.step(&mut w, &Input { jump: true, ..Default::default() });
        let mut most: f32 = 0.0;
        for _ in 0..90 {
            p.step(&mut w, &Input::default());
            most = most.max(p.land_k);
        }
        assert!(most < 0.4, "a hop: a little ({most})");
        let mut p = Player::new(100.0, 55.0);
        let mut most: f32 = 0.0;
        for _ in 0..90 {
            p.step(&mut w, &Input::default());
            most = most.max(p.land_k);
        }
        assert!(most > 0.1, "a drop of storeys: squashed ({most})");
        assert!(p.land_k < 0.05, "and it springs back");
    }

    #[test]
    fn coyote_time_and_jump_buffering() {
        // Off a ledge: a jump a few ticks late still goes.
        let mut w = World::new(400, 200, 4);
        for x in 0..100 {
            for y in 120..200 {
                w.set(x, y, Mat::Concrete);
            }
        }
        for x in 0..400 {
            for y in 190..200 {
                w.set(x, y, Mat::Concrete);
            }
        }
        let mut p = Player::new(80.0, 119.0);
        run(&mut p, &mut w, Input { move_x: 1.0, ..Default::default() }, 4);
        let mut off = 0;
        while p.on_ground && off < 60 {
            p.step(&mut w, &Input { move_x: 1.0, ..Default::default() });
            off += 1;
        }
        assert!(!p.on_ground, "walked off");
        run(&mut p, &mut w, Input { move_x: 1.0, ..Default::default() }, 3);
        p.step(&mut w, &Input { move_x: 1.0, jump: true, ..Default::default() });
        assert!(p.vy < -200.0, "late jump forgiven ({})", p.vy);
        // Falling: press jump just before landing, keep it held: it jumps on landing.
        let mut p = Player::new(200.0, 150.0);
        let mut t = 0;
        while !p.hits(&w, p.x, p.y + 8.0) && t < 200 {
            p.step(&mut w, &Input::default());
            t += 1;
        }
        let mut jumped = false;
        for _ in 0..12 {
            p.step(&mut w, &Input { jump: true, ..Default::default() });
            if p.vy < -200.0 {
                jumped = true;
                break;
            }
        }
        assert!(jumped, "a buffered jump fires on landing");
    }

    #[test]
    fn a_sprint_smashes_through_a_wall_a_walk_does_not() {
        let mut w = room();
        let mut p = Player::new(60.0, 179.0);
        run(&mut p, &mut w, Input { move_x: 1.0, ..Default::default() }, 120);
        assert_eq!(w.count(Mat::Brick), 800, "walking never breaks it");
        let mut w = room();
        let mut p = Player::new(20.0, 179.0);
        run(&mut p, &mut w, Input { move_x: 1.0, boost: true, ..Default::default() }, 90);
        assert!(w.count(Mat::Brick) < 700, "a charge goes through ({} left)", w.count(Mat::Brick));
    }

    #[test]
    fn caught_in_something_slips_out_instead_of_exploding() {
        let mut w = room();
        // A sill pokes into the body box.
        for x in 96..104 {
            for y in 160..164 {
                w.set(x, y, Mat::Brick);
            }
        }
        let bricks = w.count(Mat::Brick);
        let mut p = Player::new(100.0, 179.0);
        run(&mut p, &mut w, Input::default(), 30);
        assert_eq!(w.count(Mat::Brick), bricks, "nothing blown apart");
        assert!(!p.hits(&w, p.x, p.y), "free of it");
    }
}
