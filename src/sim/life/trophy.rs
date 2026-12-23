//! What you kept of each supe. One is worn per descent, and it does one thing.

use crate::sim::game::{Fx, Game, Well};
use crate::sim::people::{Act, Role};
use crate::sim::player::{PState, Strike, BOOST_DRAIN, SK};
use crate::sim::rival::{RKind, RState};
use crate::sim::Cue;
use macroquad::math::vec2;

/// The trophy's name, what it is, and what it does.
pub fn about(k: RKind) -> (&'static str, &'static str) {
    match k {
        RKind::Paragon => ("THE GOLDEN JAW", "Boosting costs you a third of the force."),
        RKind::Bulwark => ("A PLATE OF HIM", "Go eight seconds unhurt and the next hit does nothing."),
        RKind::Blitz => ("HIS LEFT SHOE", "Dash through danger and the world stops to look."),
        RKind::Lumen => ("HER RING LIGHT", "Badly hurt, you flare: everyone looking is blinded."),
        RKind::Gravitas => ("HIS PAPERWEIGHT", "Your dives leave a small well: what's loose goes up, then down."),
        RKind::Static => ("THE COLLECTION PLATE", "Every fifth kill, lightning takes a sixth and a seventh."),
        RKind::Riptide => ("THE WHISTLE", "Your stomp throws a wave each way, and blood won't stick to you."),
        RKind::Regal => ("THE SIGNET RING", "Officers lose their nerve just looking at you."),
        RKind::Pontifex => ("THE BENT HALO", "Your heaviest blows set people alight."),
        _ => ("", ""),
    }
}

/// The one you're wearing.
#[derive(Clone, Copy, Debug, Default)]
pub struct Worn {
    pub kind: Option<RKind>,
    /// Seconds until it does it again, out of how many.
    pub cool: f32,
    pub full: f32,
    /// It just went off (for the HUD).
    pub fired: f32,
    kills: u32,
    dash: f32,
}

impl Worn {
    pub fn new(kind: Option<RKind>) -> Worn {
        Worn { kind, ..Default::default() }
    }
}

impl Game {
    fn worn(&self, k: RKind) -> bool {
        self.life.trophy.kind == Some(k)
    }

    fn trophy_went(&mut self, cool: f32) {
        self.life.trophy.cool = cool;
        self.life.trophy.full = cool;
        self.life.trophy.fired = 0.5;
    }

    pub(super) fn trophy_strike(&mut self, s: Strike) -> Strike {
        let ready = self.life.trophy.cool <= 0.0;
        match s.kind {
            SK::Slam | SK::WallRun if self.worn(RKind::Gravitas) && ready && s.dmg > 25.0 => {
                self.trophy_went(7.0);
                self.wells.push(Well { at: s.at - vec2(0.0, 30.0), t: 0.0, r: 60.0, k: 0.7 });
                self.cues.push(Cue::Rumble(s.at, 0.4));
            }
            SK::Stomp if self.worn(RKind::Riptide) && ready => {
                self.trophy_went(4.0);
                let at = self.player.m.pos;
                for d in [-1.0, 1.0] {
                    self.flood(at + vec2(d * 14.0, -3.0), d, 70);
                }
                for p in self.people.list.iter_mut().filter(|p| !p.gone && (p.chest() - at).length() < 130.0) {
                    p.wet = p.wet.max(8.0);
                    p.burning = 0.0;
                }
                self.cues.push(Cue::Water(at));
            }
            SK::Hay | SK::Smash if self.worn(RKind::Pontifex) && s.dmg > 0.0 => {
                let mut lit = false;
                for p in self.people.list.iter_mut().filter(|p| !p.gone && !p.held && (p.chest() - s.at).length() < s.r + 8.0) {
                    p.burning = p.burning.max(3.0);
                    p.by_player = true;
                    lit = true;
                }
                if lit {
                    self.life.trophy.fired = 0.5;
                    self.cues.push(Cue::Fire(s.at));
                }
            }
            _ => {}
        }
        s
    }

    pub(crate) fn step_trophy(&mut self, dt: f32) {
        self.life.trophy.cool = (self.life.trophy.cool - dt).max(0.0);
        self.life.trophy.fired = (self.life.trophy.fired - dt).max(0.0);
        let dashed = self.player.dash_t > self.life.trophy.dash;
        self.life.trophy.dash = self.player.dash_t;
        if !self.player.alive() {
            return;
        }
        let ready = self.life.trophy.cool <= 0.0;
        let c = self.player.chest();
        match self.life.trophy.kind {
            Some(RKind::Paragon) if self.player.boosting => self.player.energy = (self.player.energy + dt * BOOST_DRAIN * 0.66).min(100.0),
            Some(RKind::Bulwark) => {
                if self.player.since_hurt > 8.0 && !self.player.ward && ready {
                    self.player.ward = true;
                    self.life.trophy.full = 8.0;
                }
                if self.player.warded {
                    self.player.warded = false;
                    self.trophy_went(8.0);
                    self.bonus_text(self.player.head() - vec2(0.0, 12.0), "SHRUGGED OFF", 0xc0c4cc);
                    self.fx.push(Fx::Ring { at: c, r: 4.0, max: 34.0, t: 0.25, col: 0xc0c4cc });
                    self.cues.push(Cue::Servo(c));
                }
            }
            Some(RKind::Blitz) if dashed && ready && self.time_bend <= 0.0 => {
                let near = self.proj.iter().any(|p| (p.pos - c).length() < 130.0 && p.vel.dot(c - p.pos) > 0.0) || self.rivals.iter().any(|r| matches!(r.state, RState::Windup { .. }) && (r.chest() - c).length() < 120.0);
                if near {
                    self.trophy_went(5.0);
                    self.time_bend = 0.75;
                    self.bonus_text(self.player.head() - vec2(0.0, 12.0), "TOO SLOW", 0xf0e040);
                    self.cues.push(Cue::Whoosh(c));
                }
            }
            Some(RKind::Lumen) if ready && self.player.hp < self.player.max_hp * 0.35 && self.player.since_hurt < 1.0 => {
                self.trophy_went(35.0);
                self.fx.push(Fx::Flash { at: c, r: 90.0, t: 0.25 });
                self.fx.push(Fx::Ring { at: c, r: 6.0, max: 260.0, t: 0.35, col: 0xffffff });
                self.cues.push(Cue::Flashbang(c));
                for i in 0..self.people.list.len() {
                    let p = &self.people.list[i];
                    if !p.standing() || (p.chest() - c).length() > 340.0 || !self.world.line_of_sight(p.head(), c) {
                        continue;
                    }
                    let p = &mut self.people.list[i];
                    if p.role.is_force() {
                        // Can't see to shoot.
                        p.act = Act::Reload;
                        p.t = 3.2;
                        p.morale -= 0.25;
                    } else if p.role == Role::Civ {
                        p.act = Act::Cower;
                        p.t = 3.0;
                    }
                }
                for r in self.rivals.iter_mut().filter(|r| r.fighting() && (r.chest() - c).length() < 260.0) {
                    r.stagger = r.stagger.max(1.2);
                }
            }
            Some(RKind::Static) => {
                let k = self.stats.civ_kills + self.stats.force_kills;
                if k < self.life.trophy.kills {
                    self.life.trophy.kills = k;
                }
                if k >= self.life.trophy.kills + 5 {
                    self.chain_lightning(c, 2, 46.0 * self.player.mods.power);
                    // What it takes doesn't count towards the next.
                    self.life.trophy.kills = self.stats.civ_kills + self.stats.force_kills;
                    self.life.trophy.fired = 0.5;
                }
            }
            Some(RKind::Riptide) => self.player.bloody = (self.player.bloody - dt * 0.5).max(0.0),
            Some(RKind::Regal) if !self.player.disguised && !matches!(self.player.state, PState::Dead { .. }) => {
                for i in 0..self.people.list.len() {
                    let p = &self.people.list[i];
                    if p.standing() && p.role.is_force() && p.act != Act::Surrender && (p.chest() - c).length() < 270.0 && self.world.line_of_sight(p.head(), c) {
                        self.people.list[i].morale -= dt * 0.085;
                    }
                }
            }
            _ => {}
        }
    }
}
