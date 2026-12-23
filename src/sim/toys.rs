//! The sandbox: toys you drop at the cursor in a free descent with the toys out.
//! Nothing earned in the sandbox is kept (see `App::finish`).

use super::game::Game;
use super::arsenal::{ArmK, Loose};
use super::gen;
use super::lab::Serum;
use super::people::Role;
use super::rival::RKind;
use super::vehicles::VKind;
use super::Cue;
use macroquad::math::{vec2, Vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toy {
    Supe,
    Crowd,
    Police,
    Army,
    Hunters,
    Car,
    Fire,
    Gas,
    Bomb,
    Flash,
    Wounded,
    Heat,
    Calm,
    Hour,
    Rain,
    God,
    /// Into whoever's under the cursor.
    Serum(Serum),
    /// One of every weapon.
    Rack,
    Rope,
    Weld,
    /// A current through whatever metal or water you point at.
    Current,
    /// Time, for everyone else.
    Freeze,
    /// The mop.
    Clean,
}

/// The picker's columns.
pub const SHELVES: [(&str, &[Toy]); 5] = [
    ("PEOPLE", &[Toy::Crowd, Toy::Wounded, Toy::Police, Toy::Army, Toy::Hunters, Toy::Supe]),
    ("SERUMS", &[Toy::Serum(Serum::Adrenaline), Toy::Serum(Serum::Rage), Toy::Serum(Serum::Brittle), Toy::Serum(Serum::Helium), Toy::Serum(Serum::Volatile), Toy::Serum(Serum::Numb)]),
    ("THINGS", &[Toy::Rack, Toy::Car, Toy::Rope, Toy::Weld]),
    ("HARM", &[Toy::Bomb, Toy::Flash, Toy::Fire, Toy::Gas, Toy::Current]),
    ("THE NIGHT", &[Toy::Freeze, Toy::Clean, Toy::Heat, Toy::Calm, Toy::Hour, Toy::Rain, Toy::God]),
];

impl Toy {
    /// Shelf by shelf, which is the order the wheel turns through.
    pub const ALL: [Toy; 28] = {
        let mut a = [Toy::Supe; 28];
        let (mut s, mut n) = (0, 0);
        while s < SHELVES.len() {
            let mut k = 0;
            while k < SHELVES[s].1.len() {
                a[n] = SHELVES[s].1[k];
                n += 1;
                k += 1;
            }
            s += 1;
        }
        a
    };

    /// What using it does, for the picker.
    pub fn hint(self) -> &'static str {
        match self {
            Toy::Supe => "Drops in and starts. C picks which.",
            Toy::Crowd => "Ten people with no idea.",
            Toy::Police => "Four officers, already having a bad shift.",
            Toy::Army => "Five soldiers, one of them with a rocket.",
            Toy::Hunters => "Nets and sonic guns.",
            Toy::Car => "Something on wheels, coming your way.",
            Toy::Fire => "Fire, where you point.",
            Toy::Gas => "Breaks the main under the road.",
            Toy::Bomb => "A bomb. Goes off.",
            Toy::Flash => "Don't look at it.",
            Toy::Wounded => "Six people who've already met you.",
            Toy::Heat => "One more star.",
            Toy::Calm => "Nobody's looking for you any more.",
            Toy::Hour => "Three hours later.",
            Toy::Rain => "On, then off.",
            Toy::God => "You can't die.",
            Toy::Serum(Serum::Adrenaline) => "They won't stay down. Take the head if you need them to.",
            Toy::Serum(Serum::Rage) => "They go for whoever's nearest. That includes you.",
            Toy::Serum(Serum::Brittle) => "Every bone breaks at a touch.",
            Toy::Serum(Serum::Helium) => "They float. The sky is not kind to them.",
            Toy::Serum(Serum::Volatile) => "Hurt them and they go off.",
            Toy::Serum(Serum::Numb) => "They carry on, whatever's missing.",
            Toy::Rack => "Every weapon there is, in a row.",
            Toy::Rope => "Twice: one end, then the other. People, vehicles, the town.",
            Toy::Weld => "Twice: this to that, for good.",
            Toy::Current => "Point at metal or water. Everything touching it finds out.",
            Toy::Freeze => "Stops time for everyone else. Again to start it.",
            Toy::Clean => "Mops up the bodies, the blood and the wrecks.",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Toy::Supe => "DROP A SUPE",
            Toy::Crowd => "A CROWD",
            Toy::Police => "POLICE",
            Toy::Army => "SOLDIERS",
            Toy::Hunters => "DECON HUNTERS",
            Toy::Car => "TRAFFIC",
            Toy::Fire => "FIRE",
            Toy::Gas => "RUPTURE THE GAS MAIN",
            Toy::Bomb => "A BOMB",
            Toy::Flash => "A FLASHBANG",
            Toy::Wounded => "THE WOUNDED",
            Toy::Heat => "ONE MORE STAR",
            Toy::Calm => "CALM DOWN",
            Toy::Hour => "LATER",
            Toy::Rain => "RAIN",
            Toy::God => "GOD MODE",
            Toy::Serum(s) => s.name(),
            Toy::Rack => "WEAPON RACK",
            Toy::Rope => "ROPE",
            Toy::Weld => "WELD",
            Toy::Current => "DEAD CURRENT",
            Toy::Freeze => "STOP TIME",
            Toy::Clean => "CLEAN UP",
        }
    }
}

impl Game {
    /// The floor (a y a person can stand at) at or below `at`.
    pub fn floor_below(&self, at: Vec2) -> f32 {
        let x = at.x as i32;
        let mut y = (at.y as i32).clamp(0, self.world.ground_y);
        while y < self.world.ground_y && !self.world.walk_blocked(x, y + 1) {
            y += 1;
        }
        y as f32
    }

    /// Use a toy at `at` (world cells). `pick` chooses which supe for `Toy::Supe`.
    /// Returns a short line for the HUD.
    pub fn toy(&mut self, t: Toy, at: Vec2, pick: usize) -> String {
        let at = vec2(at.x.clamp(40.0, self.world.w as f32 - 40.0), at.y);
        match t {
            Toy::Serum(s) => self.inject(at, s),
            Toy::Rope => self.tie(at, false),
            Toy::Weld => self.tie(at, true),
            Toy::Current => self.electrify(at),
            Toy::Rack => {
                let fy = self.floor_below(at);
                let n = ArmK::RACK.len() as f32;
                for (k, a) in ArmK::RACK.into_iter().enumerate() {
                    let x = (at.x + (k as f32 - (n - 1.0) * 0.5) * 17.0).clamp(10.0, self.world.w as f32 - 10.0);
                    let mut l = Loose::lying(a, a.wear(), vec2(x, fy - a.len() * 0.5 - 1.0));
                    l.ang = -std::f32::consts::FRAC_PI_2;
                    l.stand();
                    self.arsenal.loose.push(l);
                }
                self.cues.push(Cue::CarHit(at));
                "help yourself".into()
            }
            Toy::Freeze => {
                let f = !self.arsenal.lab.frozen;
                self.arsenal.lab.frozen = f;
                self.cues.push(if f { Cue::PowerDown(at) } else { Cue::Boom(at) });
                if f { "time's stopped".into() } else { "and go".into() }
            }
            Toy::Clean => {
                self.mop();
                self.cues.push(Cue::Water(at));
                "good as new, nearly".into()
            }
            Toy::Supe => {
                let list = self.sandbox.clone().unwrap_or_default();
                let Some(k) = list.get(pick % list.len().max(1)).copied() else { return "no supes to drop".into() };
                self.spawn_rival_at(k, vec2(at.x, at.y.min(self.world.land_at(at.x) - 40.0)));
                self.banner = Some((k.name().into(), k.tagline().into(), 2.5));
                format!("{} dropped", k.name())
            }
            Toy::Crowd => {
                self.drop_people(at, &[Role::Civ; 10]);
                "a crowd".into()
            }
            Toy::Police => {
                self.drop_people(at, &[Role::Police, Role::Police, Role::Armed, Role::Police]);
                "police".into()
            }
            Toy::Army => {
                self.drop_people(at, &[Role::Soldier, Role::Soldier, Role::Rocket, Role::Soldier, Role::Soldier]);
                "soldiers".into()
            }
            Toy::Hunters => {
                self.drop_people(at, &[Role::Netter, Role::Sonic, Role::Netter]);
                "DECON hunters".into()
            }
            Toy::Car => {
                if self.district.off_world() {
                    return "no roads up here".into();
                }
                let kinds = [VKind::Car, VKind::Van, VKind::Car, VKind::Truck, VKind::Police];
                let kind = kinds[(self.tick as usize / 7) % kinds.len()];
                let facing = if at.x < self.player.m.pos.x { 1.0 } else { -1.0 };
                self.vehicles.spawn(kind, at.x, self.world.lane_at(at.x, at.y), facing);
                "a vehicle".into()
            }
            Toy::Fire => {
                self.world.ignite(at.x as i32, at.y as i32, 10);
                self.cues.push(Cue::Fire(at));
                "fire".into()
            }
            Toy::Gas => {
                if self.district.off_world() {
                    return "no gas mains up here".into();
                }
                // Crack the main under the cursor: the chain does the rest.
                let y = self.world.ground_y + gen::GAS_DEPTH;
                let x = at.x as i32;
                let Some(px) = (0..200).flat_map(|d| [x + d, x - d]).find(|&px| self.world.get(px, y) == super::mat::GASPIPE) else {
                    return "no gas main here".into();
                };
                self.world.blast(px as f32, y as f32, 6.0, 400.0, Vec2::ZERO);
                "the gas main".into()
            }
            Toy::Flash => {
                self.flashbang(at);
                "flash out".into()
            }
            Toy::Wounded => {
                // Six already hurt: limping, bleeding, one arm useless, two who'll never stand.
                let n0 = self.people.list.len();
                self.drop_people(at, &[Role::Civ, Role::Civ, Role::Police, Role::Civ, Role::Soldier, Role::Civ]);
                for (k, p) in self.people.list[n0..].iter_mut().enumerate() {
                    p.hurt_k = 0.3 + 0.12 * k as f32;
                    match k {
                        0 => p.broken = 1,
                        1 => {
                            p.bleed = 30.0;
                            p.blood = 55.0;
                        }
                        2 => p.broken = 8,
                        3 | 5 => {
                            p.ragdoll = true;
                            p.body.sever(if k == 3 { 4 } else { 3 });
                            p.body.sever(if k == 3 { 6 } else { 5 });
                            p.bleed = 4.0;
                        }
                        _ => {
                            p.broken = 2 | 4;
                            p.blood = 70.0;
                        }
                    }
                }
                "the wounded".into()
            }
            Toy::Bomb => {
                self.world.blast(at.x, at.y, 36.0, 2.0, Vec2::ZERO);
                self.cues.push(Cue::Smash(at, 1.0));
                self.shake(0.8);
                "boom".into()
            }
            Toy::Heat => {
                let s = (self.heat.stars as usize).min(4);
                let pts = super::heat::STARS[s] - self.heat.points + 1.0;
                let p = self.player.chest();
                self.heat.add(pts.max(1.0), p);
                format!("{} stars", self.heat.stars)
            }
            Toy::Calm => {
                self.heat.points = 0.0;
                self.heat.stars = 0;
                self.heat.wanted = None;
                self.heat.last_known = None;
                "heat cleared".into()
            }
            Toy::Hour => {
                self.hour = (self.hour + 3.0) % 24.0;
                format!("{:02}:00", self.hour as i32)
            }
            Toy::Rain => {
                if self.district.off_world() {
                    return "no weather up here".into();
                }
                self.rain = if self.rain > 0.1 { 0.0 } else { 0.8 };
                if self.rain > 0.0 { "rain".into() } else { "dry".into() }
            }
            Toy::God => {
                self.god = !self.god;
                if self.god { "god mode on".into() } else { "god mode off".into() }
            }
        }
    }

    /// People dropped in a line on the floor under `at`, kept inside the building if it is one.
    fn drop_people(&mut self, at: Vec2, roles: &[Role]) {
        let fy = self.floor_below(at);
        let indoors = fy < self.world.ground_y as f32 - 4.0;
        let (mut x0, mut x1) = (30.0, self.world.w as f32 - 30.0);
        if indoors {
            if let Some(b) = self.world.buildings.iter().find(|b| (b.x0 as f32) < at.x && at.x < b.x1 as f32) {
                x0 = b.x0 as f32 + 6.0;
                x1 = b.x1 as f32 - 6.0;
            }
        }
        let n = roles.len() as f32;
        for (k, role) in roles.iter().enumerate() {
            let x = (at.x + (k as f32 - n * 0.5) * 9.0).clamp(x0, x1);
            let i = self.people.spawn(*role, x, fy - 1.0);
            let p = &mut self.people.list[i];
            p.indoors = indoors;
            p.xmin = x0;
            p.xmax = x1;
            if role.is_force() {
                p.ammo = if role.is_hunter() { 99 } else { 30 };
            }
        }
    }
}

/// Cycle the supe pick (wraps).
pub fn next_pick(pick: usize, list: &[RKind]) -> usize {
    if list.is_empty() {
        0
    } else {
        (pick + 1) % list.len()
    }
}
