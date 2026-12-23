//! Small scenes in the street that would have happened without you. Each is written in
//! `data/encounters.json`: a cast, a few props, and beats (what they say, what E offers, and what
//! happens when you do something about it). This plays them, finds room for them ahead of you, and
//! keeps them out of the way of fights and jobs. Nobody you meet twice in one descent.

use super::{release, Dress, TIP_STRANGER};
use crate::rng::Rng;
use crate::sim::body::*;
use crate::sim::game::{Fx, Game, Pickup};
use crate::sim::gen::District;
use crate::sim::mat::*;
use crate::sim::people::{Act, Ctx, How, Person, Role, Weapon};
use crate::sim::player::Held;
use crate::sim::vehicles::{VKind, VState};
use crate::sim::world::{Particle, World, PK};
use crate::sim::Cue;
use macroquad::math::{vec2, Vec2};
use serde::Deserialize;
use std::collections::VecDeque;

#[derive(Deserialize, Debug)]
pub struct Script {
    pub id: String,
    /// Who it's about, for the debrief.
    pub name: String,
    /// "street" (needs a road and houses), "town" (anywhere on Earth but the prison), "any".
    #[serde(rename = "where")]
    pub place: String,
    /// "", "night", "day", or "wanted" (only while they're looking for you).
    #[serde(default)]
    pub when: String,
    /// How you left somebody before: "clive:refused".
    #[serde(default)]
    pub needs: Option<String>,
    /// Only while you're in your coat.
    #[serde(default)]
    pub coat: bool,
    pub cast: Vec<Cast>,
    #[serde(default)]
    pub props: Vec<(String, f32)>,
    pub beats: Vec<Beat>,
    /// Checked after the beat's own.
    #[serde(default)]
    pub always: Vec<Vec<String>>,
}

#[derive(Deserialize, Debug)]
pub struct Cast {
    pub id: String,
    pub x: f32,
    #[serde(default = "minus_one")]
    pub face: f32,
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub dress: String,
    #[serde(default)]
    pub coat: String,
    #[serde(default)]
    pub pants: String,
    #[serde(default)]
    pub pose: String,
    #[serde(default)]
    pub woman: Option<bool>,
    /// Doesn't run, whatever happens next to them.
    #[serde(default)]
    pub brave: bool,
    #[serde(default)]
    pub gun: bool,
    #[serde(default)]
    pub hp: Option<f32>,
    /// Isn't there until `enter:<id>`.
    #[serde(default)]
    pub hidden: bool,
}

fn minus_one() -> f32 {
    -1.0
}

#[derive(Deserialize, Debug)]
pub struct Beat {
    pub id: String,
    #[serde(default)]
    pub say: Vec<(String, String)>,
    /// Say it all again after a pause.
    #[serde(default)]
    pub again: bool,
    /// What E does: [who or what, the words, "coat" / "claws" / "", effects...].
    #[serde(default)]
    pub offers: Vec<Vec<String>>,
    /// [when, effects...], each once.
    #[serde(default)]
    pub on: Vec<Vec<String>>,
}

/// Everything an `on` can wait for.
pub const WHENS: [&str; 10] = ["near", "reveal", "hurt", "kill", "eat", "gone", "wait", "leave", "said", "broke"];
/// Everything a scene can do.
pub const DOES: [&str; 34] = [
    "say", "ship", "news", "souls", "heat", "cool", "hide", "feed", "heal", "organ", "gun", "coat", "pose", "face", "walk", "run", "free", "panic", "convert", "fall", "spawn", "enter", "alert", "view", "style", "flag", "deed", "cue", "open", "drive", "confetti", "follow",
    "go", "end",
];

pub fn scripts() -> &'static [Script] {
    static S: std::sync::OnceLock<Vec<Script>> = std::sync::OnceLock::new();
    S.get_or_init(|| serde_json::from_str(include_str!("../../../data/encounters.json")).expect("data/encounters.json"))
}

pub fn script(id: &str) -> Option<&'static Script> {
    scripts().iter().find(|s| s.id == id)
}

pub fn pose_of(s: &str) -> Option<Pose> {
    Some(match s {
        "" | "stand" => Pose::Stand,
        "aim" => Pose::Aim,
        "film" => Pose::Film,
        "phone" => Pose::Phone,
        "kneel" => Pose::Kneel,
        "cower" => Pose::Cower,
        "hands" => Pose::Surrender,
        "wild" => Pose::Panic,
        _ => return None,
    })
}

/// Someone playing a part: they stand where they're put, or walk where they're sent, until
/// something frightens them out of it.
#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub pose: Pose,
    pub to: Option<f32>,
    pub speed: f32,
    pub brave: bool,
    /// Keeps up with you.
    pub follow: bool,
    /// Up on something.
    pub lift: f32,
}

impl Person {
    /// The part, if they've got one and aren't too frightened to go on with it. True: moved.
    pub(crate) fn act_out(&mut self, w: &World, ctx: &Ctx) -> bool {
        let Some(mut part) = self.part else { return false };
        if self.fear > 0.8 && !part.brave || self.burning > 0.0 {
            release(self);
            return false;
        }
        let dt = ctx.dt;
        self.fear = (self.fear - dt * 0.05).max(0.0);
        if part.follow && part.to.is_none() && (ctx.player.x - self.x).abs() > 34.0 && (ctx.player.y - self.y).abs() < 60.0 {
            part.to = Some(ctx.player.x - (ctx.player.x - self.x).signum() * 26.0);
            part.speed = (ctx.player_vel.x.abs() * 1.05).clamp(60.0, 150.0);
        }
        let mut speed = 0.0;
        let mut pose = part.pose;
        if let Some(x) = part.to {
            let d = x - self.x;
            let nx = self.x + d.signum() * part.speed * dt;
            let blocked = w.walk_blocked(nx as i32, self.y as i32 - 8) || w.walk_blocked(nx as i32, self.y as i32 - 24);
            if d.abs() < 3.0 || blocked {
                part.to = None;
            } else {
                self.x = nx;
                self.facing = d.signum();
                speed = part.speed;
                pose = if speed > 90.0 { Pose::Run } else { Pose::Walk };
            }
        }
        // The floor, as it goes up and down; gone altogether, they fall like anyone.
        match w.surface_below(self.x as i32, self.y as i32 - 5, 11) {
            Some(y) => self.y = y as f32,
            None => {
                release(self);
                return false;
            }
        }
        self.vx = speed * self.facing;
        self.phase += dt * if speed > 0.0 { speed * 0.16 } else { 5.0 };
        // Waving their arms about, but standing still to do it.
        let phase = if speed > 0.0 { self.phase } else { (self.phase + self.id as f32).sin() * 0.22 };
        if speed > 0.0 {
            part.lift = 0.0;
        }
        self.act = match part.pose {
            Pose::Film if speed == 0.0 => Act::Film,
            Pose::Phone if speed == 0.0 => Act::Phone,
            _ => Act::Chat,
        };
        self.t = 2.0;
        self.part = Some(part);
        let breathe = (self.phase * 0.25 + self.id as f32).sin() * 0.5;
        let aim = vec2(self.facing, 0.0);
        self.body.pose(&PoseArgs { root: vec2(self.x, self.y - part.lift), facing: self.facing, phase, pose, aim, breathe }, vec2(self.vx, 0.0), false);
        true
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PropK {
    /// A cash machine.
    Cash,
    /// A crate to stand on.
    Box,
    /// DECON's crate, with something in it.
    Crate,
    /// The black van.
    Van,
    Hearse,
    /// In the back of the hearse.
    Coffin,
    /// A ticket booth, and a bin bag.
    Booth,
    Bag,
    Arch,
    Table,
    Camera,
    /// A film light.
    Light,
    Hat,
    Shrine,
}

impl PropK {
    pub fn from_id(s: &str) -> Option<PropK> {
        Some(match s {
            "cash" => PropK::Cash,
            "box" => PropK::Box,
            "crate" => PropK::Crate,
            "van" => PropK::Van,
            "hearse" => PropK::Hearse,
            "coffin" => PropK::Coffin,
            "booth" => PropK::Booth,
            "bag" => PropK::Bag,
            "arch" => PropK::Arch,
            "table" => PropK::Table,
            "camera" => PropK::Camera,
            "light" => PropK::Light,
            "hat" => PropK::Hat,
            "shrine" => PropK::Shrine,
            _ => return None,
        })
    }

    /// The real cells under the drawing: (half width, height). Break those and it's gone.
    fn cells(self) -> (i32, i32) {
        match self {
            PropK::Cash => (7, 34),
            PropK::Box => (8, 7),
            PropK::Crate => (15, 24),
            PropK::Booth => (12, 16),
            PropK::Table => (13, 12),
            PropK::Arch | PropK::Camera | PropK::Light => (1, 24),
            _ => (0, 0),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Prop {
    pub k: PropK,
    /// Its foot.
    pub at: Vec2,
    pub flip: f32,
    pub open: bool,
    pub gone: bool,
    pub t: f32,
    n0: u32,
}

/// What somebody's saying, over their head.
#[derive(Clone, Debug)]
pub struct Bubble {
    pub who: u32,
    /// Or something that isn't a person.
    pub prop: Option<usize>,
    pub text: String,
    pub t: f32,
    pub dur: f32,
}

/// What E does here, now.
#[derive(Clone, Debug, PartialEq)]
pub struct Offer {
    pub text: String,
    pub at: Vec2,
    beat: usize,
    k: usize,
}

#[derive(Clone)]
pub struct Scene {
    pub s: &'static Script,
    /// The middle of it, and which way it faces (1: written as seen by someone coming from the left).
    pub at: Vec2,
    pub flip: f32,
    /// Everyone's id (0: not on yet), by cast order, and their vitae as it was.
    pub ids: Vec<u32>,
    hp: Vec<f32>,
    dead: Vec<bool>,
    pub props: Vec<usize>,
    pub beat: usize,
    pub t: f32,
    fired: u64,
    queue: VecDeque<(String, String)>,
    rest: f32,
    pub bubbles: Vec<Bubble>,
    /// You came close enough to be part of it.
    pub met: bool,
    pub over: Option<(String, f32)>,
}

impl Scene {
    fn who(&self, id: &str) -> Option<usize> {
        self.s.cast.iter().position(|c| c.id == id)
    }
    pub fn beat_id(&self) -> &str {
        &self.s.beats[self.beat].id
    }
}

fn hex(s: &str) -> Option<u32> {
    if s.is_empty() { None } else { u32::from_str_radix(s, 16).ok() }
}

impl Game {
    fn by_id(&self, id: u32) -> Option<usize> {
        if id == 0 { None } else { self.people.list.iter().position(|p| p.id == id) }
    }

    /// The street (or platform) at `x`, as somebody would stand on it.
    fn street_floor(&self, x: f32) -> f32 {
        let y = if self.underground() { self.ground() } else { self.world.street_at(x) };
        let xi = x as i32;
        self.world.surface_below(xi, y as i32 - 6, 14).map(|v| v as f32).unwrap_or(y)
    }

    /// Room for a scene round `x`: unbroken level ground with headroom, and nobody's fire on it.
    fn room_at(&self, x: f32) -> bool {
        let (a, b) = (x - 76.0, x + 86.0);
        if a < self.road.0.max(0.0) + 40.0 || b > self.road.1.min(self.world.w as f32) - 40.0 {
            return false;
        }
        let mut last: Option<i32> = None;
        let mut xx = a;
        while xx < b {
            let y0 = if self.underground() { self.ground() } else { self.world.street_at(xx) } as i32;
            let Some(y) = self.world.surface_below(xx as i32, y0 - 5, 10) else { return false };
            if last.map(|l| (l - y).abs() > 4).unwrap_or(false) || self.world.walk_blocked(xx as i32, y - 12) || self.world.walk_blocked(xx as i32, y - 30) || self.world.get(xx as i32, y - 3) == FIRE {
                return false;
            }
            last = Some(y);
            xx += 6.0;
        }
        true
    }

    fn script_fits(&self, s: &Script) -> bool {
        let d = self.district;
        let street = matches!(d, District::High | District::Estate | District::Docks | District::Seafront | District::Civic | District::Works | District::Sprawl);
        let place = match s.place.as_str() {
            "street" => street,
            "town" => !d.off_world() && !matches!(d, District::Prison | District::Motorway),
            _ => true,
        };
        let night = !(6.5..17.0).contains(&self.hour);
        let when = match s.when.as_str() {
            "night" => night,
            "day" => !night,
            "wanted" => (1..=2).contains(&self.heat.stars) && self.heat.unseen > 4.0,
            _ => self.heat.stars == 0,
        };
        let known = s.needs.as_ref().map(|n| n.split_once(':').map(|(k, v)| self.life.cfg.people.get(k).map(|x| x == v).unwrap_or(false)).unwrap_or(false)).unwrap_or(true);
        // Somebody whose story has moved on doesn't start it again.
        let first = s.needs.is_some() || !scripts().iter().any(|o| o.needs.as_ref().and_then(|n| n.split_once(':')).map(|(k, _)| k == s.id).unwrap_or(false) && self.life.cfg.people.contains_key(&s.id));
        place && when && known && first && (!s.coat || self.player.disguised) && !self.life.used.contains(&s.id)
    }

    /// How many scenes this descent can have.
    fn scene_room(&self) -> u32 {
        match &self.dir {
            None => 6,
            Some(d) if d.def.tutorial || !d.def.rush.is_empty() || d.def.tower => 0,
            // A job in parts, or an operation: not until it's done, and then there's time.
            Some(d) if !d.def.stages.is_empty() || crate::sim::operations::is_op(&d.def.id) => if d.done { 2 } else { 0 },
            Some(d) if d.def.id.starts_with("deep_") => (self.life.cfg.met.len() as u32 + self.world.buildings.len() as u32) % 2 + d.done as u32,
            Some(_) => 1,
        }
    }

    /// Which scene next: somebody you know first, then whoever you haven't seen lately.
    fn pick_scene(&mut self) -> Option<&'static Script> {
        let fits: Vec<&'static Script> = scripts().iter().filter(|s| self.script_fits(s)).collect();
        let wanted: Vec<_> = fits.iter().copied().filter(|s| s.when == "wanted").collect();
        if self.heat.stars > 0 {
            return wanted.first().copied();
        }
        // Off to one side of the game's own dice, so looking for a scene changes nothing else.
        let mut rng = Rng::new(self.tick ^ (self.life.placed as u64) << 40 ^ self.rng.clone().next_u64());
        let back: Vec<_> = fits.iter().copied().filter(|s| s.needs.is_some()).collect();
        if !back.is_empty() && rng.chance(0.55) {
            return Some(back[rng.int(0, back.len() as i32) as usize]);
        }
        let fresh: Vec<_> = fits.iter().copied().filter(|s| !self.life.cfg.met.contains(&s.id)).collect();
        let pool = if fresh.is_empty() { fits } else { fresh };
        if pool.is_empty() { None } else { Some(pool[rng.int(0, pool.len() as i32) as usize]) }
    }

    /// Put a scene on at `x`. `flip` is 1 if you'll come to it from the left.
    pub fn stage_scene(&mut self, id: &str, x: f32, flip: f32) -> bool {
        let Some(s) = script(id) else { return false };
        if self.life.scene.is_some() || s.beats.is_empty() {
            return false;
        }
        let at = vec2(x, self.street_floor(x));
        let mut sc = Scene { s, at, flip, ids: vec![0; s.cast.len()], hp: vec![0.0; s.cast.len()], dead: vec![false; s.cast.len()], props: Vec::new(), beat: 0, t: 0.0, fired: 0, queue: s.beats[0].say.iter().cloned().collect(), rest: 0.0, bubbles: Vec::new(), met: false, over: None };
        // Clear a little pavement.
        for p in self.people.list.iter_mut() {
            if !p.indoors && p.part.is_none() && p.standing() && (p.x - x).abs() < 60.0 && (p.x - self.cam.x).abs() > 340.0 && p.role == Role::Civ {
                p.x += if p.x < x { -90.0 } else { 90.0 };
                p.y = self.world.land_at(p.x);
            }
        }
        for k in 0..s.cast.len() {
            if !s.cast[k].hidden {
                self.bring_on(&mut sc, k);
            }
        }
        for (name, dx) in s.props.iter() {
            if let Some(k) = PropK::from_id(name) {
                let i = self.lay_prop(k, x + dx * flip, flip);
                sc.props.push(i);
            }
        }
        self.life.used.push(s.id.clone());
        self.life.placed += 1;
        self.life.sung = super::memory::song(&self.life.cfg.town).into();
        self.life.scene = Some(sc);
        true
    }

    fn bring_on(&mut self, sc: &mut Scene, k: usize) {
        let c = &sc.s.cast[k];
        let role = match c.role.as_str() {
            "police" => Role::Police,
            "netter" => Role::Netter,
            "sonic" => Role::Sonic,
            "believer" => Role::Believer,
            _ => Role::Civ,
        };
        let x = sc.at.x + c.x * sc.flip;
        let y = self.street_floor(x);
        let i = self.people.spawn(role, x, y);
        let (xmin, xmax) = (30.0, self.road.1 - 30.0);
        let p = &mut self.people.list[i];
        p.xmin = xmin;
        p.xmax = xmax;
        p.facing = c.face * sc.flip;
        p.dress = Dress::from_id(&c.dress).unwrap_or_default();
        if let Some(s) = hex(&c.coat) {
            p.shirt = s;
        }
        if let Some(s) = hex(&c.pants) {
            p.pants = s;
        }
        if let Some(w) = c.woman {
            p.female = w;
            p.hairstyle = if w { 1 } else { 0 };
        }
        if let Some(h) = c.hp {
            p.hp = h;
            p.max_hp = h;
        }
        p.sidearm = c.gun;
        let lift = if sc.s.props.iter().any(|(n, x)| n == "box" && *x == c.x) { 7.0 } else { 0.0 };
        p.part = Some(Part { pose: pose_of(&c.pose).unwrap_or(Pose::Stand), to: None, speed: 0.0, brave: c.brave, follow: false, lift });
        sc.ids[k] = p.id;
        sc.hp[k] = p.hp;
        sc.dead[k] = false;
    }

    fn lay_prop(&mut self, k: PropK, x: f32, flip: f32) -> usize {
        let y = self.street_floor(x);
        let (hw, h) = k.cells();
        let mut n = 0;
        if h > 0 {
            for yy in y as i32 - h..y as i32 {
                for xx in x as i32 - hw..=x as i32 + hw {
                    if self.world.get(xx, yy) == AIR {
                        self.world.set(xx, yy, PROP);
                        n += 1;
                    }
                }
            }
        }
        let wheels = match k {
            PropK::Van => Some((VKind::Decon, 0x1a1a1e)),
            PropK::Hearse => Some((VKind::Van, 0x141418)),
            _ => None,
        };
        if let Some((kind, col)) = wheels {
            let i = self.vehicles.spawn(kind, x, y, flip);
            let v = &mut self.vehicles.list[i];
            v.color = col;
            v.state = VState::Stop;
            v.cruise = 0.0;
            v.vel = Vec2::ZERO;
            v.goal = f32::NAN;
        }
        self.life.props.push(Prop { k, at: vec2(x, y), flip, open: false, gone: false, t: 0.0, n0: n });
        self.life.props.len() - 1
    }

    /// The vehicle a van or hearse prop is.
    fn wheels(&self, i: usize) -> Option<usize> {
        let p = &self.life.props[i];
        let kind = match p.k {
            PropK::Van => VKind::Decon,
            PropK::Hearse => VKind::Van,
            _ => return None,
        };
        self.vehicles.list.iter().position(|v| v.kind == kind && !v.gone && (v.pos.x - p.at.x).abs() < 70.0 && v.color == if kind == VKind::Van { 0x141418 } else { 0x1a1a1e })
    }

    fn step_props(&mut self, dt: f32) {
        for i in 0..self.life.props.len() {
            if self.life.props[i].gone {
                continue;
            }
            self.life.props[i].t += dt;
            let p = &self.life.props[i];
            let (at, k, n0) = (p.at, p.k, p.n0);
            match k {
                PropK::Van | PropK::Hearse => match self.wheels(i) {
                    Some(v) if !self.vehicles.list[v].exploded => {
                        let to = self.vehicles.list[v].pos;
                        self.life.props[i].at = to;
                        // Whatever's in the back goes with it.
                        for q in self.life.props.iter_mut().filter(|q| q.k == PropK::Coffin && !q.open && k == PropK::Hearse) {
                            q.at = to - vec2(0.0, 12.0);
                        }
                    }
                    _ => {
                        self.life.props[i].gone = true;
                        for q in self.life.props.iter_mut().filter(|q| q.k == PropK::Coffin && k == PropK::Hearse) {
                            q.gone = true;
                        }
                    }
                },
                _ if n0 > 0 && self.tick % 6 == 0 => {
                    let (hw, h) = k.cells();
                    let mut n = 0;
                    for y in at.y as i32 - h..at.y as i32 {
                        for x in at.x as i32 - hw..=at.x as i32 + hw {
                            n += (self.world.get(x, y) == PROP) as u32;
                        }
                    }
                    if n * 5 < n0 * 3 {
                        // What's left of it goes with it.
                        self.life.props[i].gone = true;
                        self.world.blast(at.x, at.y - h as f32 * 0.5, hw as f32 + 4.0, 20.0, Vec2::ZERO);
                    }
                }
                _ => {}
            }
        }
    }

    /// Who's offering you something, if you're close enough to take it.
    pub(crate) fn find_offer(&self) -> Option<Offer> {
        let sc = self.life.scene.as_ref()?;
        if sc.over.is_some() || !self.player.alive() || self.driving().is_some() || !matches!(self.player.held, Held::None | Held::Club { .. }) || self.qte.is_some() || self.extract.is_some() {
            return None;
        }
        let c = self.player.chest();
        // A supe on its knees comes first.
        if self.rivals.iter().any(|r| r.state == crate::sim::rival::RState::Broken && (r.chest() - c).length() < 48.0) {
            return None;
        }
        for (k, o) in sc.s.beats[sc.beat].offers.iter().enumerate() {
            if o.len() < 4 || o[2] == "coat" && !self.player.disguised || o[2] == "claws" && self.player.disguised {
                continue;
            }
            let at = self.place_of(sc, &o[0]);
            if let Some(at) = at.filter(|a| (a.x - c.x).abs() < 34.0 && (a.y - c.y).abs() < 44.0) {
                return Some(Offer { text: o[1].clone(), at, beat: sc.beat, k });
            }
        }
        None
    }

    /// Where a member of the cast (alive) or a prop is.
    fn place_of(&self, sc: &Scene, who: &str) -> Option<Vec2> {
        if let Some(k) = sc.who(who) {
            return self.by_id(sc.ids[k]).map(|i| &self.people.list[i]).filter(|p| p.standing() && p.part.is_some()).map(|p| p.chest());
        }
        let k = PropK::from_id(who)?;
        sc.props.iter().map(|i| &self.life.props[*i]).find(|p| p.k == k && !p.gone).map(|p| p.at - vec2(0.0, 14.0))
    }

    pub(crate) fn take_offer(&mut self, o: Offer) {
        let Some(sc) = self.life.scene.as_ref() else { return };
        let does: Vec<String> = sc.s.beats[o.beat].offers[o.k][3..].to_vec();
        self.cues.push(Cue::Ui);
        self.do_all(&does);
        self.life.offer = None;
    }

    fn do_all(&mut self, does: &[String]) {
        for d in does {
            self.do_one(d);
            if self.life.scene.is_none() {
                return;
            }
        }
    }

    fn do_one(&mut self, act: &str) {
        let (verb, rest) = act.split_once(':').unwrap_or((act, ""));
        let (who, arg) = rest.split_once(':').unwrap_or((rest, ""));
        let num = rest.parse::<f32>().unwrap_or(0.0);
        let c = self.player.chest();
        let head = self.player.head() - vec2(0.0, 12.0);
        let Some(mut sc) = self.life.scene.take() else { return };
        let idx = sc.who(who).map(|k| sc.ids[k]).and_then(|id| self.by_id(id));
        let mine: Vec<usize> = sc.ids.clone().into_iter().filter_map(|id| self.by_id(id)).collect();
        match verb {
            "say" => sc.queue.push_back((who.into(), arg.into())),
            "ship" => self.say("J-RV7XBH", rest),
            "news" => self.news.push(rest.into()),
            "souls" => {
                let n = num as i32;
                self.stats.souls = (self.stats.souls as i32 + n).max(0) as u32;
                self.bonus_text(head, &format!("{}{} SOUL{}", if n < 0 { "" } else { "+" }, n, if n.abs() == 1 { "" } else { "S" }), 0x60e0d0);
            }
            "heat" => {
                self.heat.add(num, c);
            }
            "cool" => {
                self.heat.points = 0.0;
                self.heat.stars = 0;
                self.heat.wanted = None;
                self.heat.last_known = None;
                self.bonus_text(head, "THEY'VE LOST YOU", 0x60e0d0);
            }
            "hide" => {
                self.life.cover = num;
                self.exposed_t = 0.0;
                if !self.player.disguised && !self.player.flying {
                    self.player.disguised = true;
                    self.player.bloody = 0.0;
                }
                self.bonus_text(head + vec2(0.0, -9.0), "NOBODY'S LOOKING", 0x60e0d0);
            }
            "feed" => self.player.feed(num),
            "heal" => self.player.hp = (self.player.hp + num).min(self.player.max_hp),
            "organ" => {
                if let Some(o) = super::diet::Organ::from_id(rest) {
                    self.digest(o, c + vec2(self.player.facing * 14.0, 0.0));
                }
            }
            "gun" => {
                if self.player.disguised {
                    if let Some((weapon, ammo)) = self.player.gun.replace((Weapon::Pistol, 12)) {
                        self.pickups.push(Pickup { pos: c, vel: vec2(0.0, -80.0), weapon, ammo });
                    }
                    self.bonus_text(head, "PISTOL", 0xd0d0c0);
                    self.cues.push(Cue::Reach(c));
                }
                for i in mine.iter() {
                    self.people.list[*i].sidearm = false;
                }
            }
            "coat" => {
                if let Some(s) = hex(rest) {
                    self.player.coat = s;
                    self.player.bloody *= 0.25;
                    self.bonus_text(head, "NEW COAT", 0x60e0d0);
                    self.cues.push(Cue::Whoosh(c));
                }
            }
            "pose" => {
                if let (Some(i), Some(ps)) = (idx, pose_of(arg)) {
                    if let Some(p) = &mut self.people.list[i].part {
                        p.pose = ps;
                    }
                }
            }
            "face" => {
                if let Some(i) = idx {
                    let p = &mut self.people.list[i];
                    p.facing = match arg {
                        "you" => (c.x - p.x).signum(),
                        "away" => -(c.x - p.x).signum(),
                        _ => sc.flip,
                    };
                }
            }
            "walk" | "run" | "follow" => {
                if let Some(i) = idx {
                    let away = arg.parse::<f32>().unwrap_or(0.0);
                    let p = &mut self.people.list[i];
                    if let Some(q) = &mut p.part {
                        if verb == "follow" {
                            q.follow = true;
                        } else {
                            // Running is running away from you; walking is where they're told.
                            let dir = if verb == "run" { if p.x >= c.x { 1.0 } else { -1.0 } } else { sc.flip };
                            q.to = Some(p.x + dir * away);
                            q.speed = if verb == "run" { 130.0 } else { 40.0 };
                            q.follow = false;
                            q.brave = true;
                        }
                    }
                }
            }
            "free" => {
                if rest == "all" {
                    for i in mine {
                        release(&mut self.people.list[i]);
                    }
                } else if let Some(i) = idx {
                    release(&mut self.people.list[i]);
                }
            }
            "panic" => {
                for i in mine {
                    let p = &mut self.people.list[i];
                    // (Anyone already sent off goes where they were sent.)
                    if p.standing() && p.role == Role::Civ && p.part.and_then(|q| q.to).is_none() {
                        release(p);
                        p.fear = 2.0;
                        p.danger = c;
                    }
                }
            }
            "convert" => {
                if let Some(i) = idx {
                    let p = &mut self.people.list[i];
                    if p.standing() {
                        p.role = Role::Believer;
                        p.shirt = 0xd8d4c8;
                        p.pants = 0xc8c4b8;
                        if let Some(q) = &mut p.part {
                            q.pose = Pose::Kneel;
                            q.brave = true;
                        }
                    }
                }
            }
            "fall" => {
                if let Some(i) = idx {
                    let p = &self.people.list[i];
                    if p.standing() {
                        let (at, f) = (p.chest(), p.facing);
                        let mut cues = std::mem::take(&mut self.cues);
                        self.people.method = How::Other;
                        self.people.hurt(i, at, vec2(-f * 240.0, -150.0), 5.0, &mut self.world, &mut cues, false);
                        self.cues = cues;
                        self.cues.push(Cue::Punch(at));
                        if let Some(k) = sc.who(who) {
                            sc.hp[k] = self.people.list[i].hp;
                        }
                    }
                }
            }
            "spawn" => {
                // spawn:<role>:<n>, from both ends of the street.
                let role = match who {
                    "netter" => Role::Netter,
                    "sonic" => Role::Sonic,
                    "armed" => Role::Armed,
                    _ => Role::Police,
                };
                for k in 0..arg.parse::<i32>().unwrap_or(1) {
                    let side = if k % 2 == 0 { 1.0 } else { -1.0 };
                    let x = (self.player.m.pos.x + side * (250.0 + 14.0 * k as f32)).clamp(40.0, self.road.1.min(self.world.w as f32) - 40.0);
                    let y = self.street_floor(x);
                    let i = self.people.spawn(role, x, y);
                    let p = &mut self.people.list[i];
                    p.act = Act::Pursue;
                    p.xmin = 30.0;
                    p.xmax = self.road.1 - 30.0;
                }
            }
            "enter" => {
                if let Some(k) = sc.who(who) {
                    if sc.ids[k] == 0 {
                        self.bring_on(&mut sc, k);
                    }
                }
            }
            "alert" => {
                for i in mine {
                    let p = &mut self.people.list[i];
                    if p.role.is_force() {
                        release(p);
                    }
                }
                self.exposed_t = 12.0;
                self.heat.seen(c);
                self.heat.add(20.0, c);
            }
            "view" => {
                // A clip nobody minds: views, and no police.
                let k = self.tick as usize;
                self.feed.push(crate::sim::game::Post { handle: ["@dazza_77", "@big_shaz", "@realpeylegossip", "@crunchy_seb"][k % 4].into(), caption: rest.into(), views: 4000.0, rate: 9000.0, t: 0.0 });
                if self.feed.len() > 8 {
                    self.feed.remove(0);
                }
                self.fx.push(Fx::Flash { at: c + vec2(-30.0 * sc.flip, -4.0), r: 26.0, t: 0.12 });
                self.cues.push(Cue::Ui);
            }
            "style" => self.style.add_bonus(num),
            "flag" => self.life.flags.push((who.into(), arg.into())),
            "deed" => self.life.deeds.push(rest.into()),
            "cue" => {
                let cue = match rest {
                    "knock" => Cue::Kick(sc.at),
                    "bell" => Cue::Bell(sc.at),
                    "punch" => Cue::Punch(sc.at),
                    "horn" => Cue::Horn(sc.at),
                    "creak" => Cue::Creak(sc.at),
                    _ => Cue::Ui,
                };
                self.cues.push(cue);
            }
            "open" => {
                if let Some(k) = PropK::from_id(rest) {
                    for i in sc.props.iter() {
                        let p = &mut self.life.props[*i];
                        if p.k == k {
                            p.open = true;
                            self.cues.push(Cue::Creak(p.at));
                            if k == PropK::Crate {
                                self.cues.push(Cue::Smash(p.at, 0.4));
                            }
                        }
                    }
                }
            }
            "drive" => {
                let k = PropK::from_id(rest);
                for i in sc.props.clone() {
                    if Some(self.life.props[i].k) == k {
                        if let Some(v) = self.wheels(i) {
                            let v = &mut self.vehicles.list[v];
                            v.cruise = 130.0;
                            v.state = VState::Drive;
                            v.vel.x = v.facing * 30.0;
                        }
                    }
                }
                // What was waiting to be loaded is loaded.
                for i in sc.props.iter() {
                    let p = &mut self.life.props[*i];
                    if p.k == PropK::Crate && k == Some(PropK::Van) && !p.gone {
                        p.gone = true;
                        let (hw, h) = PropK::Crate.cells();
                        for y in p.at.y as i32 - h..p.at.y as i32 {
                            for x in p.at.x as i32 - hw..=p.at.x as i32 + hw {
                                if self.world.get(x, y) == PROP {
                                    self.world.set(x, y, AIR);
                                }
                            }
                        }
                    }
                }
            }
            "confetti" => {
                for k in 0..90 {
                    let col = [0xf4f0e8, 0xe08098, 0xf0d060, 0x80c0e0, 0xc090e0][k % 5];
                    let x = sc.at.x + self.rng.sym() * 60.0;
                    let v = vec2(self.rng.sym() * 60.0, -self.rng.range(20.0, 140.0));
                    self.world.parts_push(Particle { x, y: sc.at.y - self.rng.range(20.0, 60.0), vx: v.x, vy: v.y, col, kind: PK::Dust, mat: AIR, life: 1.4 + self.rng.f() * 1.6, size: 1 });
                }
                self.cues.push(Cue::Bell(sc.at));
            }
            "go" => {
                if let Some(b) = sc.s.beats.iter().position(|b| b.id == rest) {
                    sc.beat = b;
                    sc.t = 0.0;
                    sc.fired = 0;
                    // Anything a line back set off still gets said, then the new beat's.
                    sc.queue.retain(|_| true);
                    sc.queue.extend(sc.s.beats[b].say.iter().cloned());
                }
            }
            "end" => {
                if sc.over.is_none() {
                    sc.over = Some((rest.into(), 0.0));
                    self.life.met.push((sc.s.id.clone(), rest.into()));
                }
            }
            _ => {}
        }
        self.life.scene = Some(sc);
    }

    /// Has this `on` come about?
    fn came_about(&self, sc: &Scene, when: &str) -> bool {
        let (k, arg) = when.split_once(':').unwrap_or((when, ""));
        let c = self.player.chest();
        let d = (c - sc.at).length();
        let person = || sc.who(arg);
        let hit = |f: &dyn Fn(usize) -> bool| match person() {
            Some(k) => f(k),
            None => (0..sc.ids.len()).any(f),
        };
        match k {
            "near" => {
                let close = d < 84.0;
                match arg {
                    "coat" => close && self.player.disguised,
                    "claws" => close && !self.player.disguised,
                    _ => close,
                }
            }
            "reveal" => !self.player.disguised && d < 170.0 && self.world.line_of_sight(sc.at - vec2(0.0, 22.0), c),
            "hurt" => hit(&|k| sc.ids[k] != 0 && self.by_id(sc.ids[k]).map(|i| self.people.list[i].hp < sc.hp[k] - 0.5 || self.people.list[i].held).unwrap_or(false)),
            "kill" => hit(&|k| sc.dead[k] && self.by_id(sc.ids[k]).map(|i| self.people.list[i].how != How::Harvest).unwrap_or(true)),
            "eat" => hit(&|k| sc.dead[k] && self.by_id(sc.ids[k]).map(|i| self.people.list[i].how == How::Harvest).unwrap_or(false)),
            "gone" => hit(&|k| sc.dead[k]),
            "wait" => sc.t >= arg.parse().unwrap_or(0.0),
            "leave" => sc.met && d > 460.0,
            "said" => sc.queue.is_empty() && sc.bubbles.is_empty(),
            "broke" => PropK::from_id(arg).map(|k| sc.props.iter().any(|i| self.life.props[*i].k == k && self.life.props[*i].gone)).unwrap_or(false),
            _ => false,
        }
    }

    pub(crate) fn step_strangers(&mut self, dt: f32) {
        if !self.life.props.is_empty() {
            self.step_props(dt);
        }
        if self.life.scene.is_none() {
            self.look_for_room(dt);
            return;
        }
        // Somebody has to be able to hear it.
        let c = self.player.chest();
        let mut sc = self.life.scene.take().unwrap();
        let d = (c - sc.at).length();
        for k in 0..sc.ids.len() {
            if !sc.dead[k] && sc.ids[k] != 0 {
                sc.dead[k] = self.by_id(sc.ids[k]).map(|i| !self.people.list[i].alive).unwrap_or(true);
            }
        }
        if d < 200.0 && !sc.met {
            sc.met = true;
            self.life.scene = Some(sc);
            self.tip(TIP_STRANGER, "People have lives. Listen, then use one: walk up in your coat, or don't bother with the coat.");
            sc = self.life.scene.take().unwrap();
        }
        // Things have got louder than this.
        let loud = self.heat.stars >= 4 || self.rivals.iter().any(|r| r.fighting()) || self.bigs.iter().any(|b| b.alive()) || self.riot.on || self.extract.is_some();
        if loud && sc.over.is_none() || !sc.met && d > 1500.0 {
            for id in sc.ids.iter() {
                if let Some(i) = self.by_id(*id) {
                    release(&mut self.people.list[i]);
                }
            }
            if sc.met {
                self.life.met.push((sc.s.id.clone(), "cut short".into()));
            } else if !loud && sc.over.is_none() {
                // Never met, and not over without you: it can turn up somewhere else.
                self.life.used.retain(|u| *u != sc.s.id);
            }
            self.life.next = 30.0;
            return;
        }
        // The talking: one at a time, and only while there's someone to hear it.
        for b in sc.bubbles.iter_mut() {
            b.t += dt;
        }
        let people = &self.people.list;
        sc.bubbles.retain(|b| b.t < b.dur && (b.prop.is_some() || people.iter().any(|p| p.id == b.who && p.alive && !p.gone)));
        if d < 330.0 && sc.bubbles.iter().all(|b| b.t > b.dur - 0.1) {
            sc.rest -= dt;
            if sc.rest <= 0.0 {
                match sc.queue.pop_front() {
                    Some((who, text)) => {
                        let text = text.replace("{deed}", &self.life.sung);
                        let dur = 1.5 + text.chars().count() as f32 * 0.052;
                        let id = sc.who(&who).map(|k| sc.ids[k]).unwrap_or(0);
                        let prop = PropK::from_id(&who).and_then(|k| sc.props.iter().copied().find(|i| self.life.props[*i].k == k && !self.life.props[*i].gone));
                        let there = prop.is_some() || self.by_id(id).map(|i| self.people.list[i].alive && !self.people.list[i].gone).unwrap_or(false);
                        if there {
                            if prop.is_some() {
                                self.cues.push(Cue::Kick(sc.at));
                            }
                            sc.bubbles.push(Bubble { who: id, prop, text, t: 0.0, dur });
                        }
                        sc.rest = 0.25;
                    }
                    None if sc.s.beats[sc.beat].again && sc.over.is_none() => {
                        sc.queue.extend(sc.s.beats[sc.beat].say.iter().cloned());
                        sc.rest = 4.0;
                    }
                    None => {}
                }
            }
        }
        if sc.met {
            sc.t += dt;
        }
        if let Some((_, t)) = &mut sc.over {
            *t += dt;
            if (*t > 1.5 && sc.queue.is_empty() && sc.bubbles.is_empty()) || *t > 14.0 {
                // That's that. Anyone left goes about their day.
                for id in sc.ids.iter() {
                    if let Some(i) = self.by_id(*id) {
                        let p = &mut self.people.list[i];
                        if p.part.map(|q| q.to.is_none()).unwrap_or(false) || *t > 14.0 {
                            release(p);
                        }
                    }
                }
                self.life.next = self.rng.clone().range(32.0, 58.0);
                return;
            }
            self.life.scene = Some(sc);
            return;
        }
        let s = sc.s;
        let beat = sc.beat;
        let own = s.beats[beat].on.len();
        self.life.scene = Some(sc);
        for (k, on) in s.beats[beat].on.iter().chain(s.always.iter()).enumerate() {
            let sc = self.life.scene.as_ref().unwrap();
            // The beat's own are forgotten when it changes; the rest only ever happen once.
            let bit = 1u64 << if k < own { k } else { 32 + k - own };
            if sc.fired & bit != 0 || !self.came_about(sc, &on[0]) {
                continue;
            }
            self.life.scene.as_mut().unwrap().fired |= bit;
            let does = &on[1..];
            let always = self.life.scene.as_ref().unwrap().fired & !0xffff_ffff;
            self.do_all(does);
            if let Some(sc) = &mut self.life.scene {
                sc.fired |= always;
                if sc.beat != beat || sc.over.is_some() {
                    break;
                }
            }
        }
        self.wind_up();
    }

    /// Nobody left to play it, or you've walked away: it's over.
    fn wind_up(&mut self) {
        let Some(sc) = &self.life.scene else { return };
        if sc.over.is_some() {
            return;
        }
        let c = self.player.chest();
        let playing = sc.ids.iter().any(|id| self.by_id(*id).map(|i| self.people.list[i].alive && self.people.list[i].part.is_some()).unwrap_or(false));
        let thing = sc.s.beats[sc.beat].offers.iter().any(|o| PropK::from_id(&o[0]).is_some() && self.place_of(sc, &o[0]).is_some());
        // Or you've stood there gawping until they've run out of things to say.
        let far = sc.met && ((c - sc.at).length() > 620.0 || sc.t > 100.0);
        // The last word's still to come.
        let soon = sc.s.beats[sc.beat].on.iter().any(|o| o[0].strip_prefix("wait:").and_then(|n| n.parse::<f32>().ok()).map(|n| n <= 8.0 && sc.t <= n).unwrap_or(false));
        if !playing && !thing && !soon || far {
            let out = if far { "left them to it" } else if sc.dead.iter().zip(sc.ids.iter()).all(|(d, id)| *d || *id == 0) { "nobody left" } else { "they ran" };
            self.do_one(&format!("end:{}", out));
        }
    }

    /// The next one: far enough ahead that you don't see it start, when it's quiet.
    fn look_for_room(&mut self, dt: f32) {
        if !self.events || self.stats.time < 6.0 {
            return;
        }
        let wanted = self.heat.stars > 0;
        if !self.calm(if wanted { 2 } else { 0 }) || wanted && self.heat.unseen < 4.0 {
            return;
        }
        self.life.next -= if wanted { dt * 2.0 } else { dt };
        if self.life.next > 0.0 || self.tick % 20 != 0 || self.life.placed >= self.scene_room() {
            return;
        }
        // Up on a roof or in the sky, there's no street to be on.
        if (self.player.m.pos.y - self.street_floor(self.player.m.pos.x)).abs() > 90.0 {
            return;
        }
        let v = self.player.m.vel.x;
        let way = if v.abs() > 20.0 { v.signum() } else { self.player.facing };
        for w in [way, -way] {
            // After dark, by a lamp if there is one.
            let night = !(6.5..19.0).contains(&self.hour);
            let lit = |g: &Game, x: f32| g.lamps.iter().any(|l| (l.x - x).abs() < 40.0);
            let mut spots: Vec<f32> = (0..16).map(|k| self.cam.x + w * (430.0 + 24.0 * k as f32)).collect();
            if night {
                spots.sort_by_key(|x| !lit(self, *x));
            }
            for x in spots {
                if self.room_at(x) {
                    match self.pick_scene() {
                        Some(s) => {
                            self.stage_scene(&s.id, x, w);
                        }
                        None => self.life.next = 15.0,
                    }
                    return;
                }
            }
        }
        self.life.next = 4.0;
    }
}
