//! The town going about its business: strangers in the street (`life/strangers.rs`), what you've
//! eaten (`life/diet.rs`), what you wear of the supes you've taken (`life/trophy.rs`), and what
//! each district remembers of you (`life/memory.rs`).

pub mod diet;
pub mod memory;
pub mod strangers;
pub mod trophy;

use super::game::Game;
use super::people::{Act, Role};
use super::player::{Held, Input};
use super::profile::Profile;
use super::rival::RKind;
use crate::DT;
use macroquad::math::vec2;

/// First-time tips (bits of `Profile::tips`).
pub const TIP_STRANGER: u32 = 30;
pub const TIP_DIET: u32 = 31;

/// What someone's wearing over their clothes, or carrying: who they are, at a glance.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Dress {
    #[default]
    Plain,
    /// Works in an office.
    Lanyard,
    /// Has had a few, and is having another.
    Pint,
    Balaclava,
    /// A dog collar and a book.
    Collar,
    /// The groom-to-be: a tutu and an L-plate.
    Stag,
    Veil,
    Groom,
    TopHat,
    /// A peaked cap.
    Cap,
    /// A napkin, tucked in.
    Bib,
    Beret,
    /// A foam suit of you.
    Foam,
    /// A cape, off the peg.
    Cape,
    Clipboard,
    Guitar,
    /// A paper hat.
    Party,
    /// The Falling Light's hood.
    Hood,
}

impl Dress {
    pub fn from_id(s: &str) -> Option<Dress> {
        use Dress::*;
        Some(match s {
            "" | "plain" => Plain,
            "lanyard" => Lanyard,
            "pint" => Pint,
            "balaclava" => Balaclava,
            "collar" => Collar,
            "stag" => Stag,
            "veil" => Veil,
            "groom" => Groom,
            "tophat" => TopHat,
            "cap" => Cap,
            "bib" => Bib,
            "beret" => Beret,
            "foam" => Foam,
            "cape" => Cape,
            "clipboard" => Clipboard,
            "guitar" => Guitar,
            "party" => Party,
            "hood" => Hood,
            _ => return None,
        })
    }
}

/// What a descent brings down with it, from the profile.
#[derive(Clone, Debug, Default)]
pub struct LifeCfg {
    /// The supe whose trophy you're wearing.
    pub trophy: Option<RKind>,
    /// What this district remembers.
    pub town: memory::TownMemory,
    /// Strangers you've met and how you left it ("clive": "refused").
    pub people: std::collections::BTreeMap<String, String>,
    /// The last few you met, so they aren't the first you meet again.
    pub met: Vec<String>,
}

impl LifeCfg {
    pub fn from_profile(p: &Profile, d: super::gen::District) -> LifeCfg {
        LifeCfg {
            trophy: p.memory_trophy.as_deref().and_then(RKind::from_str).filter(|k| p.has(*k)),
            town: p.memory_town.get(d.id()).cloned().unwrap_or_default(),
            people: p.memory_people.clone(),
            met: p.memory_met.clone(),
        }
    }
}

/// State for one descent (`Game::life`).
#[derive(Clone, Default)]
pub struct Life {
    pub cfg: LifeCfg,
    /// What's in you: the newest last, three at most.
    pub organs: Vec<diet::Organ>,
    /// The newest organ's card: seconds left on screen.
    pub organ_t: f32,
    /// An organ on its way from them to you: (what, where from, seconds since).
    pub going_down: Option<(diet::Organ, macroquad::math::Vec2, f32)>,
    pub(crate) had_slick: bool,
    pub(crate) sway: f32,
    pub(crate) seen_posts: u32,
    pub trophy: trophy::Worn,
    /// The district's memory, made visible.
    pub marks: Vec<memory::Mark>,
    remembers_said: bool,
    /// The scene playing out in the street, and everything about scenes this descent.
    pub scene: Option<strangers::Scene>,
    pub props: Vec<strangers::Prop>,
    pub(crate) next: f32,
    pub(crate) placed: u32,
    pub used: Vec<String>,
    /// Who you met, and how it came out.
    pub met: Vec<(String, String)>,
    /// What to remember about them.
    pub flags: Vec<(String, String)>,
    pub deeds: Vec<String>,
    /// Somebody's looking the other way for you (seconds).
    pub cover: f32,
    /// E means the person in front of you, this tick.
    pub offer: Option<strangers::Offer>,
    /// What the use key's called (the app fills it in).
    pub use_key: &'static str,
    /// The deed the busker sings about.
    pub(crate) sung: String,
}

impl Game {
    /// Once, when the town's built and peopled.
    pub fn begin_life(&mut self, cfg: LifeCfg) {
        self.life.trophy = trophy::Worn::new(cfg.trophy);
        self.life.cfg = cfg;
        self.life.next = 16.0;
        self.dress_people();
        self.dress_town();
    }

    /// Who works where: people in offices wear a lanyard, people in pubs have a drink in hand, and
    /// a few of each are out on the pavement.
    fn dress_people(&mut self) {
        use super::gen::Style;
        let night = !(6.5..17.0).contains(&self.hour);
        for p in self.people.list.iter_mut().filter(|p| p.role == Role::Civ && p.kit == 0 && p.dress == Dress::Plain) {
            let h = crate::rng::hash2(p.id as i32, p.shirt as i32, 41) % 100;
            if p.indoors {
                let mid = (p.xmin + p.xmax) * 0.5;
                let st = self.world.buildings.iter().find(|b| mid >= b.x0 as f32 && mid <= b.x1 as f32).map(|b| Style::from_u8(b.style));
                p.dress = match st {
                    Some(Style::Office | Style::Dep) if h < 75 => Dress::Lanyard,
                    Some(Style::Pub) if h < 80 => Dress::Pint,
                    _ => Dress::Plain,
                };
            } else if night && h < 13 {
                p.dress = Dress::Pint;
            } else if !night && h < 14 {
                p.dress = Dress::Lanyard;
            }
        }
    }

    /// E, when somebody's offering you something: it goes to them and to nothing else. Also the
    /// drink, if you've had one: your aim swims.
    pub(crate) fn life_input(&mut self, inp: &Input) -> Option<Input> {
        let mut out = None;
        self.life.offer = self.find_offer();
        if inp.use_p {
            if let Some(o) = self.life.offer.clone() {
                self.take_offer(o);
                out = Some(Input { use_p: false, ..*inp });
            }
        }
        if self.has_organ(diet::Organ::Drunk) && self.qte.is_none() {
            self.life.sway += DT;
            let t = self.life.sway;
            let i = out.unwrap_or(*inp);
            let c = self.player.chest();
            let a = (t * 1.7).sin() * 0.13 + (t * 0.73).sin() * 0.1;
            let aim = c + (i.aim - c).rotate(vec2(a.cos(), a.sin()));
            out = Some(Input { aim, ..i });
        }
        out
    }

    /// Once a tick, after the vehicles and before the world. `dt` is world time (slowed by QTEs).
    pub(crate) fn step_life(&mut self, _inp: &Input, dt: f32) {
        if self.cinematic {
            return;
        }
        self.step_diet(dt);
        self.step_trophy(dt);
        self.step_strangers(dt);
        // Somebody's looking the other way.
        if self.life.cover > 0.0 {
            self.life.cover -= dt;
            if self.player.disguised {
                self.recog = 0.0;
                self.exposed_t = 0.0;
                if self.violence_t <= 0.0 && self.heat.unseen > 1.0 {
                    self.heat.points = (self.heat.points - dt * 24.0).max(0.0);
                }
            } else {
                self.life.cover = 0.0;
            }
        }
        if !self.life.remembers_said && self.stats.time > 9.0 && self.banner.is_none() && self.lines.is_empty() {
            self.life.remembers_said = true;
            let t = &self.life.cfg.town;
            if self.events && self.dir.is_none() && t.weight >= 18.0 {
                let s = if t.weight > 65.0 { "They remember you here. The boards, the flowers, the rifles. All for you." } else { "They remember you here. Look at the walls." };
                self.say("J-RV7XBH", s);
            }
        }
    }

    /// Who the person in your hand is, for the hint ("E  eat: FLAK GUT").
    pub fn in_hand(&self) -> Option<diet::Organ> {
        match self.player.held {
            Held::Person(i) => self.people.list.get(i).filter(|p| !p.gone).and_then(diet::Organ::of),
            _ => None,
        }
    }

    /// Nothing going on that a quiet word would get in the way of.
    pub(crate) fn calm(&self, stars: u8) -> bool {
        self.heat.stars <= stars
            && (stars > 0 || self.violence_t <= 0.0)
            && self.qte.is_none()
            && !self.rivals.iter().any(|r| r.fighting())
            && !self.bigs.iter().any(|b| b.alive())
            && !self.riot.on
            && self.conditions.riot.is_none()
            && self.extract.is_none()
            && self.end.is_none()
            && self.cut.is_none()
            && self.finisher.is_none()
            && self.duel.is_none()
            && self.support.armed.is_none()
            && self.player.alive()
    }
}

/// What the descent leaves behind in the profile. Returns lines for the debrief.
pub fn settle(p: &mut Profile, g: &Game) -> Vec<(String, String)> {
    let mut lines = Vec::new();
    for (id, out) in g.life.met.iter() {
        p.memory_met.retain(|m| m != id);
        p.memory_met.push(id.clone());
        if let Some(s) = strangers::scripts().iter().find(|s| s.id == *id) {
            lines.push((s.name.clone(), out.to_uppercase()));
        }
    }
    let n = p.memory_met.len();
    if n > 9 {
        p.memory_met.drain(..n - 9);
    }
    for (k, v) in g.life.flags.iter() {
        p.memory_people.insert(k.clone(), v.clone());
    }
    memory::settle(p, g);
    if lines.len() > 1 {
        // One line however many you met: the page is full enough.
        let n = lines.len();
        lines = vec![("Strangers met".into(), format!("{}", n))];
    }
    lines
}

/// Forces and staff who aren't playing a part any more go back to what they do.
pub(crate) fn release(p: &mut super::people::Person) {
    if p.part.take().is_some() {
        p.act = if p.role.is_force() { Act::Pursue } else { Act::Idle };
        p.t = 0.6;
    }
}
