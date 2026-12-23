//! You are what you eat. Three organs at a time, the newest pushing out the oldest, each a gift
//! from whoever it belonged to. Ordinary people are only food; it's the others you choose.

use super::{Dress, TIP_DIET};
use crate::sim::game::{Fx, Game};
use crate::sim::people::{How, Person, Role, Weapon};
use crate::sim::player::{Mods, PState, Strike, SK};
use crate::sim::world::{Particle, PK};
use crate::sim::Cue;
use macroquad::math::{vec2, Vec2};

/// The most you can carry.
pub const FULL: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Organ {
    Police,
    Armed,
    Soldier,
    Netter,
    Sonic,
    Believer,
    Office,
    Drunk,
    /// The man who asked.
    Willing,
    /// The reserve list's finest.
    Fame,
    Supe,
    Warden,
}

impl Organ {
    pub const ALL: [Organ; 12] = [Organ::Police, Organ::Armed, Organ::Soldier, Organ::Netter, Organ::Sonic, Organ::Believer, Organ::Office, Organ::Drunk, Organ::Willing, Organ::Fame, Organ::Supe, Organ::Warden];

    pub fn id(self) -> &'static str {
        match self {
            Organ::Police => "police",
            Organ::Armed => "armed",
            Organ::Soldier => "soldier",
            Organ::Netter => "netter",
            Organ::Sonic => "sonic",
            Organ::Believer => "believer",
            Organ::Office => "office",
            Organ::Drunk => "drunk",
            Organ::Willing => "willing",
            Organ::Fame => "fame",
            Organ::Supe => "supe",
            Organ::Warden => "warden",
        }
    }

    pub fn from_id(s: &str) -> Option<Organ> {
        Organ::ALL.into_iter().find(|o| o.id() == s)
    }

    pub fn name(self) -> &'static str {
        match self {
            Organ::Police => "FLAT FEET",
            Organ::Armed => "TRIGGER FINGER",
            Organ::Soldier => "FLAK GUT",
            Organ::Netter => "SLICK GLANDS",
            Organ::Sonic => "LOUD THROAT",
            Organ::Believer => "FAITH",
            Organ::Office => "OVERTIME",
            Organ::Drunk => "DUTCH COURAGE",
            Organ::Willing => "A FAVOUR",
            Organ::Fame => "FAME GLAND",
            Organ::Supe => "EXCEPTIONAL MEAT",
            Organ::Warden => "CLAMPED SPINE",
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            Organ::Police => "Your stomp lands like a precinct.",
            Organ::Armed => "Your punches come a third faster.",
            Organ::Soldier => "Bullets glance off.",
            Organ::Netter => "Nets slide off.",
            Organ::Sonic => "The clap carries further, and your dives go off like one.",
            Organ::Believer => "You mend even while they're shooting.",
            Organ::Office => "Force comes back twice as fast. Powers are ready sooner.",
            Organ::Drunk => "Harder punches. Wobblier ones.",
            Organ::Willing => "You're hardly hungry at all.",
            Organ::Fame => "Every clip of you pays, and tells them nothing.",
            Organ::Supe => "Stronger, quicker, slightly pleased with yourself.",
            Organ::Warden => "Hardly anything can throw you.",
        }
    }

    /// What its owner would give you, if anything.
    pub fn of(p: &Person) -> Option<Organ> {
        Some(match p.role {
            Role::Police => Organ::Police,
            Role::Armed => Organ::Armed,
            Role::Soldier | Role::Rocket => Organ::Soldier,
            Role::Netter => Organ::Netter,
            Role::Sonic => Organ::Sonic,
            Role::Believer => Organ::Believer,
            Role::Civ => match p.dress {
                Dress::Lanyard | Dress::Clipboard => Organ::Office,
                Dress::Pint | Dress::Stag => Organ::Drunk,
                Dress::Bib => Organ::Willing,
                Dress::Cape => Organ::Fame,
                _ => return None,
            },
        })
    }

    /// The parts of it that are only numbers.
    fn mods(self, m: &mut Mods, on: bool) {
        let k = |v: &mut f32, by: f32| *v *= if on { by } else { 1.0 / by };
        match self {
            Organ::Soldier => k(&mut m.bullet, 0.4),
            Organ::Office => k(&mut m.energy_regen, 2.0),
            Organ::Willing => k(&mut m.hunger, 0.12),
            Organ::Supe => {
                k(&mut m.power, 1.12);
                k(&mut m.speed, 1.07);
            }
            _ => {}
        }
    }
}

impl Game {
    pub fn has_organ(&self, o: Organ) -> bool {
        self.life.organs.contains(&o)
    }

    /// Eating person `i`: whatever they had, you have. Called as they're harvested.
    pub(crate) fn digest_person(&mut self, i: usize) {
        if let Some(o) = self.people.list.get(i).and_then(Organ::of) {
            let at = self.people.list[i].body.p[crate::sim::body::CHEST];
            self.digest(o, at);
        }
    }

    /// Take an organ in: a fresh one of a kind you have replaces it, a fourth pushes out the first.
    pub fn digest(&mut self, o: Organ, from: Vec2) {
        if let Some(k) = self.life.organs.iter().position(|x| *x == o) {
            self.life.organs.remove(k);
        } else {
            if self.life.organs.len() >= FULL {
                let old = self.life.organs.remove(0);
                self.organ_switch(old, false);
            }
            self.organ_switch(o, true);
        }
        self.life.organs.push(o);
        self.life.organ_t = 4.5;
        self.life.going_down = Some((o, from, 0.0));
        self.bonus_text(from - vec2(0.0, 26.0), o.name(), 0xffb0a0);
        self.tip(TIP_DIET, "You keep what you eat: three of their organs at a time, newest in, oldest out. Choose who.");
    }

    fn organ_switch(&mut self, o: Organ, on: bool) {
        o.mods(&mut self.player.mods, on);
        match o {
            Organ::Netter if on => {
                self.life.had_slick = self.rules.slick;
                self.rules.slick = true;
            }
            Organ::Netter => self.rules.slick = self.life.had_slick,
            Organ::Armed => self.player.quick = if on { 1.35 } else { 1.0 },
            Organ::Fame => self.life.seen_posts = self.stats.posts,
            _ => {}
        }
    }

    /// How much further the clap carries.
    pub(crate) fn loud(&self) -> f32 {
        if self.has_organ(Organ::Sonic) { 1.35 } else { 1.0 }
    }

    /// Your blows, as they leave you: what you've eaten and what you're wearing change them.
    pub(crate) fn life_strike(&mut self, s: Strike) -> Strike {
        let mut s = s;
        match s.kind {
            SK::Stomp => {
                if self.has_organ(Organ::Police) {
                    s.r *= 1.7;
                    s.dmg *= 1.6;
                    s.imp *= 1.5;
                    s.lift *= 1.2;
                }
            }
            SK::Jab | SK::Cross | SK::Hay | SK::Smash if s.dmg > 0.0 && self.has_organ(Organ::Drunk) => {
                s.dmg *= 1.45;
                s.imp *= 1.25;
            }
            SK::Slam | SK::WallRun if self.has_organ(Organ::Sonic) && s.dmg > 25.0 => self.burp(s.at - vec2(0.0, 10.0)),
            _ => {}
        }
        self.trophy_strike(s)
    }

    /// A dive on a sonic trooper's throat: guns out of hands, everyone in reach over.
    fn burp(&mut self, c: Vec2) {
        let r = 150.0;
        self.fx.push(Fx::Ring { at: c, r: 6.0, max: r, t: 0.3, col: 0xa0d0ff });
        self.cues.push(Cue::Sonic(c));
        let mut cues = std::mem::take(&mut self.cues);
        let mut guns = Vec::new();
        self.people.method = How::Power;
        for i in 0..self.people.list.len() {
            let p = &self.people.list[i];
            let d = p.chest() - c;
            if p.gone || p.held || !p.alive || d.length() > r {
                continue;
            }
            let dir = d.normalize_or(vec2(0.0, -1.0));
            if let Some(w) = p.weapon().filter(|w| matches!(w, Weapon::Pistol | Weapon::Rifle)) {
                guns.push(crate::sim::game::Pickup { pos: p.chest(), vel: dir * 200.0 + vec2(0.0, -160.0), weapon: w, ammo: 12 });
            }
            let at = p.chest();
            self.people.hurt(i, at, dir * 380.0 + vec2(0.0, -240.0), 8.0, &mut self.world, &mut cues, true);
            let p = &mut self.people.list[i];
            p.disarmed |= p.role.is_force();
            p.down_t = 0.0;
        }
        self.cues = cues;
        self.pickups.extend(guns);
    }

    pub(crate) fn step_diet(&mut self, dt: f32) {
        self.life.organ_t = (self.life.organ_t - dt).max(0.0);
        if let Some(g) = &mut self.life.going_down {
            g.2 += dt;
            if g.2 > 0.9 {
                self.life.going_down = None;
            }
        }
        if self.life.organs.is_empty() || !self.player.alive() {
            return;
        }
        let c = self.player.chest();
        if self.has_organ(Organ::Believer) && self.player.since_hurt <= 3.5 && !self.player.starving() {
            self.player.hp = (self.player.hp + 6.5 * self.player.mods.regen * dt).min(self.player.max_hp);
            if self.tick % 24 == 0 {
                self.world.parts_push(Particle { x: c.x + self.rng.sym() * 8.0, y: c.y + 6.0, vx: 0.0, vy: -40.0, col: 0xffe8b0, kind: PK::Spark, mat: 0, life: 0.6, size: 1 });
            }
        }
        if self.has_organ(Organ::Office) {
            for k in self.power_cd.iter_mut() {
                *k = (*k - dt * 0.5).max(0.0);
            }
        }
        if self.has_organ(Organ::Soldier) && self.player.since_hurt < dt * 1.5 && self.player.hit_flash > 0.0 {
            // Off it goes, with a noise.
            let f = -self.player.facing;
            for _ in 0..5 {
                let v = vec2(f * self.rng.range(60.0, 260.0), -self.rng.range(40.0, 220.0));
                self.world.parts_push(Particle { x: c.x + f * 5.0, y: c.y + self.rng.sym() * 8.0, vx: v.x, vy: v.y, col: 0xffe8a0, kind: PK::Spark, mat: 0, life: 0.25, size: 1 });
            }
        }
        if self.has_organ(Organ::Warden) {
            if let PState::Knocked { t } = self.player.state {
                if t > 0.12 {
                    self.player.state = PState::Knocked { t: 0.1 };
                    self.player.m.vel *= 0.3;
                    self.cues.push(Cue::Servo(c));
                }
            }
        }
        if self.has_organ(Organ::Fame) && self.stats.posts > self.life.seen_posts {
            let n = self.stats.posts - self.life.seen_posts;
            self.life.seen_posts = self.stats.posts;
            self.stats.souls += 3 * n;
            self.heat.points = (self.heat.points - 16.0 * n as f32).max(0.0);
            self.bonus_text(self.player.head() - vec2(0.0, 16.0), "ADORED  +3 SOULS", 0xffd060);
        }
    }
}
