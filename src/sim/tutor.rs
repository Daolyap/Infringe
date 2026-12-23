//! The practice descent: lessons that advance when you do the thing.
//! Text uses the action placeholders of `app::bound` ({left}, {jump}, ...).

use super::game::Game;
use super::player::{Held, PState, SK};

/// Title and instruction for each lesson, in order.
pub const LESSONS: [(&str, &str); 10] = [
    ("WALK", "{left} / {right} to walk. Hold {dash} to sprint."),
    ("THE SKIN", "You are wearing a human, and nothing a human can't do works in it. {disguise} takes it off."),
    ("FLY", "{jump} to jump. {jump} again in the air to fly; hold it to climb, {down} to land."),
    ("PUNCH", "Walk up to someone. LMB punches; tap it three times for a chain."),
    ("GRAB", "RMB grabs the nearest person."),
    ("THROW", "While you hold them, RMB throws them where you aim: hard enough goes through walls. LMB swings them like a club."),
    ("FEED", "Grab another and press {use} to eat them. It heals you and feeds you."),
    ("SMASH", "Hold LMB to wind up, aim with the mouse, and let go."),
    ("SLAM", "{slam} stomps. In the air, {slam} dives and slams down."),
    ("DRESS", "{disguise} puts the human back on. Do it where nobody is looking: whoever sees you change knows your face."),
];

/// Where the practice descent is up to.
#[derive(Clone, Debug, Default)]
pub struct Tutor {
    pub step: usize,
    /// Seconds on this lesson (the card fades in).
    pub t: f32,
    x0: f32,
    fly_t: f32,
    held: bool,
    harvested: u32,
}

impl Tutor {
    pub fn done(&self) -> bool {
        self.step >= LESSONS.len()
    }
}

impl Game {
    pub(crate) fn step_tutor(&mut self, dt: f32) {
        let Some(mut tu) = self.tutor.take() else { return };
        if tu.done() {
            self.tutor = Some(tu);
            return;
        }
        if tu.t == 0.0 {
            tu.x0 = self.player.m.pos.x;
            tu.held = matches!(self.player.held, Held::Person(_));
            tu.harvested = self.stats.harvested;
        }
        tu.t += dt;
        // A safe afternoon: nobody calls the police until the lessons are done.
        self.heat.points = 0.0;
        self.heat.stars = 0;
        let p = &self.player;
        let held = matches!(p.held, Held::Person(_));
        let ok = tu.t > 0.8
            && match tu.step {
                0 => (p.m.pos.x - tu.x0).abs() > 90.0,
                1 => !p.disguised,
                2 => {
                    if p.flying {
                        tu.fly_t += dt;
                    }
                    tu.fly_t > 1.0
                }
                3 => matches!(p.state, PState::Punch { hit: true, .. }),
                4 => held,
                5 => {
                    let thrown = tu.held && !held && !matches!(p.state, PState::Harvest { .. });
                    tu.held = held;
                    thrown
                }
                6 => self.stats.harvested > tu.harvested,
                7 => matches!(p.state, PState::Smash { .. }),
                8 => self.strikes.iter().any(|s| matches!(s.kind, SK::Stomp | SK::Slam)),
                _ => p.disguised,
            };
        if ok {
            tu.step += 1;
            tu.t = 0.0;
            self.cues.push(super::Cue::Ui);
            if tu.done() {
                self.say("J-RV7XBH", "That is all of it. The rest is appetite. Hold R to come home.");
            }
        }
        self.tutor = Some(tu);
    }
}
