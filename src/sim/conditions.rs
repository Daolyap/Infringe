//! What the night is like: weather, and orders that change the rules. Picked per descent.

use super::body::{Pose, PoseArgs, CHEST, LFOOT, RFOOT};
use super::game::{Fx, Game, ProjK};
use super::gen::District;
use super::mat::*;
use super::people::{Act, How, Role};
use super::player::Input;
use super::rival::RKind;
use super::vehicles::{VKind, VState};
use super::world::{Particle, World, PK};
use super::Cue;
use crate::rng::{hash2, Rng};
use macroquad::math::{vec2, Vec2};

/// A condition of the descent. `GameCfg::conditions` lists the ones in force.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Snow,
    Fog,
    Storm,
    Heatwave,
    /// Mains off, streets dark.
    Blackout,
    /// Everyone's told to stay in: armed patrols, few civilians.
    Curfew,
    /// A crowd that's already fighting the police.
    Unrest,
    /// DECON are on the ground before you are.
    Hunted,
    /// The ship can't hear you: no calls, until their van's a wreck.
    Jammed,
    /// Everyone's filming.
    Viral,
}

impl Kind {
    pub const ALL: [Kind; 10] = [Kind::Snow, Kind::Fog, Kind::Storm, Kind::Heatwave, Kind::Blackout, Kind::Curfew, Kind::Unrest, Kind::Hunted, Kind::Jammed, Kind::Viral];

    pub fn name(self) -> &'static str {
        match self {
            Kind::Snow => "SNOW",
            Kind::Fog => "FOG",
            Kind::Storm => "STORM",
            Kind::Heatwave => "HEATWAVE",
            Kind::Blackout => "BLACKOUT",
            Kind::Curfew => "CURFEW",
            Kind::Unrest => "UNREST",
            Kind::Hunted => "HUNTED",
            Kind::Jammed => "JAMMED",
            Kind::Viral => "VIRAL",
        }
    }

    pub fn from_name(s: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|k| k.name().eq_ignore_ascii_case(s))
    }

    /// One line: what it does to the night.
    pub fn desc(self) -> &'static str {
        match self {
            Kind::Snow => "Cars slide. You leave a trail, and if you're bleeding they can follow it.",
            Kind::Fog => "Nobody sees far, you included. The helicopters stay at home.",
            Kind::Storm => "Wind throws what flies. Lightning takes whatever's highest. Don't be it.",
            Kind::Heatwave => "Everyone's outside, everything's dry. Fires run. So do you, on more meat.",
            Kind::Blackout => "The mains are off. They have torches. You have eyes.",
            Kind::Curfew => "Patrols, and an empty street. A man out walking is a suspect.",
            Kind::Unrest => "They've started without you: a crowd and the police, already at it.",
            Kind::Hunted => "DECON got here first. Up close, a disguise doesn't fool them.",
            Kind::Jammed => "The ship can't hear you. Wreck DECON's jammer van and it can.",
            Kind::Viral => "Every phone is out. Clips spread further, and pay you for it.",
        }
    }

    /// What the handler says about it on the way down.
    pub fn line(self) -> &'static str {
        match self {
            Kind::Snow => "Snow. They've closed the schools and nothing else. Mind what you drip on it.",
            Kind::Fog => "Fog. I can't see you from here. I'll have to go by the screaming.",
            Kind::Storm => "There's a storm over you. Lightning likes the tallest thing out. Consider being short.",
            Kind::Heatwave => "Thirty-four degrees. They've all come outside to be uncomfortable together.",
            Kind::Blackout => "The mains have failed. I'd like to say that was me.",
            Kind::Curfew => "There's a curfew. If you must be human, be human indoors.",
            Kind::Unrest => "They're fighting each other down there. Try not to feel left out.",
            Kind::Hunted => "DECON are already down there. Somebody told them. I'm looking into who.",
            Kind::Jammed => "You're breaking up. They've a van with a dish on it. If you can hear this, sit on it.",
            Kind::Viral => "They're all filming tonight. Your left side is better.",
        }
    }

    /// Weather: at most one at a time, and none off world.
    pub fn weather(self) -> bool {
        matches!(self, Kind::Snow | Kind::Fog | Kind::Storm | Kind::Heatwave)
    }

    /// How much harder it makes things: added to the souls paid (0.1 is 10%).
    pub fn bonus(self) -> f32 {
        match self {
            Kind::Hunted => 0.3,
            Kind::Jammed => 0.2,
            Kind::Fog | Kind::Storm | Kind::Curfew => 0.15,
            _ => 0.1,
        }
    }
}

/// The ones that can hold here: no weather off world, and no more than one kind of it.
pub fn legal(list: &[Kind], d: District) -> Vec<Kind> {
    let mut out: Vec<Kind> = Vec::new();
    for k in list {
        if out.contains(k) || k.weather() && (d.off_world() || out.iter().any(|o| o.weather())) {
            continue;
        }
        out.push(*k);
    }
    out
}

/// Whatever the night happens to be like: nothing special about half the time.
pub fn roll(seed: u64, d: District) -> Vec<Kind> {
    let mut rng = Rng::new(seed ^ 0xC0_4D17);
    let n = match rng.int(0, 10) {
        0..=3 => 0,
        4..=7 => 1,
        _ => 2,
    };
    let picks: Vec<Kind> = (0..n * 3).map(|_| *rng.pick(&Kind::ALL)).collect();
    let mut v = legal(&picks, d);
    v.truncate(n as usize);
    v
}

/// First-time tip bits (kept high, clear of `game::tip`).
pub const TIP_TRAIL: u32 = 26;
pub const TIP_HIGHEST: u32 = 27;

/// Lying snow on one column: the surface it's on (under 0: none) and how deep, in 32nds of a cell.
#[derive(Clone, Copy, Debug)]
pub struct Drift {
    pub y: i16,
    pub d: u8,
}

/// Something thrown in the riot.
#[derive(Clone, Copy, Debug)]
pub struct Missile {
    pub pos: Vec2,
    pub vel: Vec2,
    pub petrol: bool,
    pub t: f32,
}

/// A crowd and a police line, at each other.
#[derive(Clone, Debug)]
pub struct Riot {
    /// Where they meet, and the side the crowd's on.
    pub x: f32,
    pub side: f32,
    pub mob: Vec<u32>,
    pub line: Vec<u32>,
    pub thrown: Vec<Missile>,
    cool: f32,
    baton: f32,
}

/// A stroke of lightning, for drawing.
#[derive(Clone, Debug)]
pub struct Bolt {
    pub pts: Vec<Vec2>,
    pub t: f32,
}

/// State for one descent (`Game::conditions`).
#[derive(Clone, Default)]
pub struct Conditions {
    pub list: Vec<Kind>,
    /// Seconds since you landed.
    pub t: f32,
    pub wind: f32,
    wind_dir: f32,
    /// The first thing under the sky in every column (weather only).
    pub roof: Vec<i16>,
    /// Snow on the roofs and open ground, and along the street in front of the buildings.
    pub snow: Vec<Drift>,
    pub street: Vec<Drift>,
    /// Your blood on the snow: where, and how old.
    pub trail: Vec<(Vec2, f32)>,
    trail_said: f32,
    trail_x: f32,
    /// Where lightning is gathering: how long until it goes.
    pub gather: Option<(f32, f32)>,
    pub gather_at: Vec2,
    pub bolts: Vec<Bolt>,
    next_strike: f32,
    /// Vehicles as they were a tick ago (snow keeps them going).
    cars: Vec<Vec2>,
    pub riot: Option<Riot>,
    /// DECON's jammer: where it is while it's working.
    pub jammer: Option<Vec2>,
    challenged: f32,
}

/// A jammer van is told from the rest by a clock no van needs.
const JAM_TAG: f32 = 1.0e9;

impl Conditions {
    pub fn has(&self, k: Kind) -> bool {
        self.list.contains(&k)
    }
}

fn press(d: &mut [Drift], x: f32, y: f32, half: i32, to: u8) {
    for xx in (x as i32 - half).max(0)..=(x as i32 + half) {
        let Some(c) = d.get_mut(xx as usize) else { return };
        if c.y >= 0 && (c.y as f32 - y).abs() <= 4.0 {
            c.d = c.d.min(to);
        }
    }
}

/// How deep it lies by nature, in 32nds: drifts, thinner on slopes and thin things.
fn depth(x: i32) -> u8 {
    let f = x as f32;
    let n = (f * 0.031).sin() * 0.8 + (f * 0.083 + 2.0).sin() * 0.5 + (hash2(x / 2, 3, 91) % 32) as f32 / 40.0;
    ((3.6 + n) * 32.0) as u8
}

fn roofs(w: &World) -> Vec<i16> {
    let mut r = vec![-1i16; w.w as usize];
    let mut left = w.w;
    for y in 0..w.h {
        for x in 0..w.w {
            if r[x as usize] < 0 && blocks_body(w.mat[(y * w.w + x) as usize]) {
                r[x as usize] = y as i16;
                left -= 1;
            }
        }
        if left == 0 {
            break;
        }
    }
    r
}

impl Game {
    pub fn condition(&self, k: Kind) -> bool {
        self.conditions.has(k)
    }

    /// The wind now, -1..1 (flight, thrown things, smoke).
    pub fn wind(&self) -> f32 {
        self.conditions.wind
    }

    /// How much the weather hides (0-1), as the dark does.
    pub fn haze(&self) -> f32 {
        if self.conditions.list.is_empty() {
            return 0.0;
        }
        let c = &self.conditions;
        if c.has(Kind::Fog) {
            0.82
        } else if c.has(Kind::Storm) {
            0.25
        } else if c.has(Kind::Snow) {
            0.12
        } else {
            0.0
        }
    }

    /// The ship can't hear you.
    pub fn jammed(&self) -> bool {
        self.conditions.has(Kind::Jammed) && self.conditions.jammer.is_some()
    }

    /// How much further a clip goes tonight.
    pub(crate) fn clip_reach(&mut self) -> f32 {
        if !self.condition(Kind::Viral) {
            return 1.0;
        }
        self.stats.souls += 2;
        let at = self.player.head() - vec2(0.0, 24.0);
        self.bonus_text(at, "+2 SOULS", 0x80c0ff);
        3.0
    }

    /// Disguised, but wrong for tonight: out during a curfew, or too close to a hunter who was
    /// here first.
    pub(crate) fn out_of_place(&self) -> bool {
        if self.conditions.list.is_empty() || !self.player.disguised {
            return false;
        }
        let c = self.player.chest();
        let sight = 1.0 - 0.6 * self.haze().max(self.dark);
        if self.condition(Kind::Curfew) && !self.world.indoors_at(c.x as i32, c.y as i32) && self.eyes_on(c, 160.0 * sight, false) {
            return true;
        }
        self.condition(Kind::Hunted) && self.eyes_on(c, 95.0, true)
    }

    fn eyes_on(&self, c: Vec2, r: f32, hunters: bool) -> bool {
        self.people.list.iter().any(|p| p.standing() && p.role.is_force() && (!hunters || p.role.is_hunter()) && p.act != Act::Surrender && (p.chest() - c).length() < r && self.world.line_of_sight(p.chest() - vec2(0.0, 8.0), c))
    }

    /// Put the night's conditions in place (at the end of `Game::new`).
    pub(crate) fn begin_conditions(&mut self, list: Vec<Kind>) {
        let list = legal(&list, self.district);
        if list.is_empty() {
            return;
        }
        self.conditions.list = list.clone();
        self.conditions.wind_dir = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
        // A power cut and a curfew are both for after dark.
        if (list.contains(&Kind::Blackout) || list.contains(&Kind::Curfew)) && (6.0..20.0).contains(&self.hour) && !self.district.off_world() {
            self.hour = 21.5;
        }
        if list.iter().any(|k| k.weather()) {
            self.conditions.roof = roofs(&self.world);
        }
        for k in list {
            match k {
                Kind::Snow => self.lay_snow(),
                Kind::Fog => {}
                Kind::Storm => {
                    self.rain = 0.95;
                    self.conditions.next_strike = 6.0;
                }
                Kind::Heatwave => {
                    self.rain = 0.0;
                    self.world.dry = 2.6;
                    self.player.hunger_k *= 1.2;
                    self.more_people(30);
                }
                Kind::Blackout => {
                    self.dark = 0.9;
                    self.dark_to = 0.92;
                }
                Kind::Curfew => self.clear_the_street(),
                Kind::Unrest => {
                    let x = self.player.m.pos.x + 620.0;
                    if self.district == super::gen::District::Prison {
                        // Inside, they've their own way of doing it.
                        let at = vec2(x, self.ground());
                        self.start_riot(at, 26);
                    } else {
                        self.start_riot_simple(x);
                    }
                }
                Kind::Hunted => self.hunters_first(),
                Kind::Jammed => self.park_jammer(),
                Kind::Viral => {
                    self.more_people(8);
                    for i in 0..self.people.list.len() {
                        let film = self.rng.chance(0.75);
                        let p = &mut self.people.list[i];
                        if p.role == Role::Civ && !p.indoors && film {
                            p.film_k = 0.1;
                        }
                    }
                }
            }
            if !self.cinematic {
                self.say("J-RV7XBH", k.line());
            }
        }
    }

    fn road_x(&mut self, away: f32) -> f32 {
        let you = self.player.m.pos.x;
        let (a, b) = (self.road.0 + 60.0, (self.road.1 - 60.0).max(self.road.0 + 61.0));
        loop {
            let x = self.rng.range(a, b);
            if (x - you).abs() > away || b - a < away * 3.0 {
                return x;
            }
        }
    }

    /// Somewhere to stand near `x`: the street, if there is one.
    fn stand(&mut self, role: Role, x: f32) -> usize {
        let x = x.clamp(self.road.0 + 20.0, self.road.1 - 20.0);
        let g = self.ground();
        let i = self.people.spawn(role, x, g);
        let p = &mut self.people.list[i];
        p.xmin = self.road.0 + 30.0;
        p.xmax = self.road.1 - 30.0;
        i
    }

    fn more_people(&mut self, per: i32) {
        let n = ((self.road.1 - self.road.0) as i32 / 7000).max(1) * per;
        for _ in 0..n {
            let x = self.road_x(170.0);
            self.stand(Role::Civ, x);
        }
    }

    fn clear_the_street(&mut self) {
        let mut rng = self.rng.fork();
        self.people.list.retain(|p| p.role != Role::Civ || p.indoors || rng.chance(0.14));
        let off = self.district.off_world();
        let mut x = self.road.0 + 420.0;
        let you = self.player.m.pos.x;
        while x < self.road.1 - 200.0 {
            if (x - you).abs() > 260.0 {
                for k in 0..2 {
                    let i = self.stand(if off { Role::Armed } else { Role::Police }, x + 14.0 * k as f32);
                    let p = &mut self.people.list[i];
                    p.act = Act::Pursue;
                    p.beat = Some((x - 190.0 + 14.0 * k as f32, x + 190.0 + 14.0 * k as f32));
                }
                if !off && self.rng.chance(0.4) {
                    let g = self.ground();
                    let i = self.vehicles.spawn(VKind::Police, x + 80.0, g, -1.0);
                    let v = &mut self.vehicles.list[i];
                    v.state = VState::Stop;
                    v.cruise = 0.0;
                    v.vel = Vec2::ZERO;
                    v.unloaded = true;
                    v.siren = false;
                }
            }
            x += self.rng.range(520.0, 760.0);
        }
        self.news.push("CURFEW IN FORCE. YOUR HOME IS SAFE. STAY AWAY FROM THE WINDOWS OF IT".into());
    }

    fn hunters_first(&mut self) {
        self.hunters = self.hunters.max(2);
        let you = self.player.m.pos.x;
        for k in 0..4 {
            let x = (you + 430.0 + 640.0 * k as f32 + self.rng.range(-60.0, 60.0)).min(self.road.1 - 120.0);
            for (j, role) in [Role::Netter, Role::Sonic, Role::Netter].into_iter().take(if k == 0 { 2 } else { 3 }).enumerate() {
                let off = 18.0 * j as f32;
                let i = self.stand(role, x + off);
                let p = &mut self.people.list[i];
                p.act = Act::Pursue;
                p.ammo = 99;
                p.beat = Some((x - 150.0 + off, x + 150.0 + off));
            }
            if k % 2 == 0 {
                self.park_van(x + 90.0);
            }
        }
        self.news.push("DECON VANS SEEN IN TOWN: 'ROUTINE', SAY MEN IN HOODS".into());
    }

    fn park_van(&mut self, x: f32) -> usize {
        let g = self.ground();
        let i = self.vehicles.spawn(VKind::Decon, x.clamp(self.road.0 + 60.0, self.road.1 - 60.0), g, -1.0);
        let v = &mut self.vehicles.list[i];
        v.state = VState::Stop;
        v.cruise = 0.0;
        v.vel = Vec2::ZERO;
        i
    }

    fn park_jammer(&mut self) {
        let you = self.player.m.pos.x;
        let mut x = you + self.rng.range(700.0, 1100.0);
        if x > self.road.1 - 100.0 {
            x = you - 900.0;
        }
        let i = self.park_van(x);
        self.vehicles.list[i].cool = JAM_TAG;
        self.vehicles.list[i].hp = 300.0;
        self.conditions.jammer = Some(self.vehicles.list[i].pos);
        for s in [-34.0, 40.0] {
            let i = self.stand(Role::Armed, x + s);
            self.people.list[i].act = Act::Pursue;
            self.people.list[i].facing = s.signum();
        }
    }

    // ------------------------------------------------------------- every tick

    /// Once a tick, after the vehicles and before the world. `dt` is world time (slowed by QTEs).
    pub(crate) fn step_conditions(&mut self, _inp: &Input, dt: f32) {
        if self.conditions.list.is_empty() {
            return;
        }
        self.conditions.t += dt;
        let t = self.conditions.t;
        // Wind: gusts on a steady blow.
        let blow = if self.condition(Kind::Storm) {
            0.62 + 0.38 * (t * 0.7).sin() * (t * 0.23 + 1.0).sin() + 0.12 * (t * 2.9).sin()
        } else if self.condition(Kind::Snow) {
            0.12
        } else {
            0.0
        };
        self.conditions.wind = blow * self.conditions.wind_dir;
        if !self.conditions.roof.is_empty() {
            self.keep_roofs();
        }
        for k in self.conditions.list.clone() {
            match k {
                Kind::Snow => self.step_snow(dt),
                Kind::Fog => {
                    // Nothing flies in this.
                    self.heat.heli_t = self.heat.heli_t.max(20.0);
                    self.heat.jet_t = self.heat.jet_t.max(20.0);
                }
                Kind::Storm => self.step_storm(dt),
                Kind::Heatwave => {
                    // The pressure's gone: a burst main barely runs.
                    for s in self.world.springs.iter_mut() {
                        s.2 -= dt * 3.0;
                    }
                }
                Kind::Blackout => {
                    if self.support.eclipse <= 0.0 {
                        self.dark_to = self.dark_to.max(0.92);
                    }
                }
                Kind::Curfew => {
                    // Nobody drives.
                    self.vehicles.traffic_t = self.vehicles.traffic_t.max(1.0);
                    self.challenge(dt);
                }
                Kind::Hunted => self.challenge(dt),
                Kind::Jammed => self.step_jammer(),
                Kind::Unrest => {}
                Kind::Viral => {}
            }
        }
        if self.conditions.riot.is_some() {
            self.step_riot_simple(dt);
        }
    }

    /// Something for whoever's caught you out to say.
    fn challenge(&mut self, dt: f32) {
        self.conditions.challenged -= dt;
        if self.conditions.challenged > 0.0 || self.recog < 0.3 || !self.out_of_place() {
            return;
        }
        self.conditions.challenged = 7.0;
        let c = self.player.chest();
        let near = self.people.list.iter().filter(|p| p.standing() && p.role.is_force()).min_by(|a, b| (a.chest() - c).length().total_cmp(&(b.chest() - c).length()));
        if let Some(p) = near {
            let s = if p.role.is_hunter() { "THAT ONE'S WARM" } else { ["OI! CURFEW!", "BIT LATE, ISN'T IT, SIR?", "WHERE DO YOU LIVE?"][(self.tick % 3) as usize] };
            let at = p.head() - vec2(0.0, 14.0);
            self.bonus_text(at, s, 0xffd080);
        }
    }

    fn step_jammer(&mut self) {
        if self.conditions.jammer.is_none() {
            return;
        }
        match self.vehicles.list.iter().find(|v| v.cool > JAM_TAG * 0.5 && !v.gone && !v.exploded) {
            Some(v) => self.conditions.jammer = Some(v.center()),
            None => {
                self.conditions.jammer = None;
                let c = self.player.head() - vec2(0.0, 18.0);
                self.bonus_text(c, "SIGNAL CLEAR", 0x60e0d0);
                self.cues.push(Cue::QteGood);
                self.say("J-RV7XBH", "There you are. I'd started talking to myself. Signal if you want anything sent down.");
            }
        }
    }

    /// Columns whose roof has gone, or that something's landed on, near the camera.
    fn keep_roofs(&mut self) {
        let x0 = (self.cam.x as i32 - 340).max(0);
        let x1 = (self.cam.x as i32 + 340).min(self.world.w - 1);
        for x in x0..=x1 {
            let y = self.conditions.roof[x as usize] as i32;
            if y < 0 {
                continue;
            }
            if !blocks_body(self.world.get(x, y)) {
                let mut yy = y;
                while yy < self.world.h && !blocks_body(self.world.get(x, yy)) {
                    yy += 1;
                }
                self.conditions.roof[x as usize] = yy.min(self.world.h - 1) as i16;
            } else if y > 0 && blocks_body(self.world.get(x, y - 1)) {
                let mut yy = y - 1;
                while yy > 0 && blocks_body(self.world.get(x, yy - 1)) {
                    yy -= 1;
                }
                self.conditions.roof[x as usize] = yy as i16;
            }
        }
    }

    // ------------------------------------------------------------- snow

    fn lay_snow(&mut self) {
        let w = &self.world;
        let roof = &self.conditions.roof;
        let mut snow = vec![Drift { y: -1, d: 0 }; w.w as usize];
        let mut street = snow.clone();
        for x in 0..w.w {
            let i = x as usize;
            let y = roof[i];
            if y >= 0 {
                // Not on the water.
                let wet = matches!(w.get(x, y as i32 - 1), WATER);
                let slope = (roof[(i + 1).min(roof.len() - 1)] - roof[i.saturating_sub(1)]).abs();
                let thin = if matches!(w.get(x, y as i32), LAMP | POST | GLASS) { 40 } else { 255 };
                snow[i] = Drift { y, d: if wet { 0 } else { (depth(x) as f32 * (1.0 - (slope as f32 * 0.09).min(0.6))) as u8 }.min(thin) };
            }
        }
        for b in w.buildings.iter().filter(|b| b.ground == w.ground_y) {
            for x in b.x0.max(0)..=b.x1.min(w.w - 1) {
                street[x as usize] = Drift { y: b.ground as i16, d: depth(x) * 3 / 4 };
            }
        }
        self.conditions.snow = snow;
        self.conditions.street = street;
        self.conditions.trail_x = self.player.m.pos.x;
    }

    fn step_snow(&mut self, dt: f32) {
        let x0 = (self.cam.x as i32 - 340).max(0);
        let x1 = (self.cam.x as i32 + 340).min(self.world.w - 1);
        let mut puffs = Vec::new();
        {
            let c = &mut self.conditions;
            for x in x0..=x1 {
                let i = x as usize;
                let y = c.roof[i];
                let s = &mut c.snow[i];
                if s.y != y {
                    // What it lay on has moved: it comes down with it.
                    if s.d > 20 && y > s.y && s.y >= 0 {
                        puffs.push(vec2(x as f32, s.y as f32));
                    }
                    *s = Drift { y, d: 0 };
                }
                if s.d > 0 && matches!(self.world.get(x, y as i32 - 1), FIRE) {
                    s.d = 0;
                }
                let st = &mut c.street[i];
                if st.y >= 0 && st.d > 0 && (matches!(self.world.get(x, st.y as i32 - 1), FIRE) || !blocks_body(self.world.get(x, st.y as i32))) {
                    st.d = 0;
                }
            }
            // It's still coming down: tracks fill over a minute or two.
            for _ in 0..14 {
                let x = self.rng.int(x0, x1 + 1);
                let i = x as usize;
                let most = depth(x);
                for s in [&mut c.snow[i], &mut c.street[i]] {
                    if s.y >= 0 && s.d < most && blocks_body(self.world.get(x, s.y as i32)) && self.world.get(x, s.y as i32 - 1) == AIR {
                        s.d += 1;
                    }
                }
            }
        }
        for (k, p) in puffs.into_iter().enumerate() {
            if k % 3 == 0 {
                self.world.parts_push(Particle { x: p.x, y: p.y, vx: self.rng.sym() * 30.0, vy: -self.rng.f() * 30.0, col: 0xf0f6ff, kind: PK::Dust, mat: AIR, life: 1.0 + self.rng.f(), size: 2 });
            }
        }
        // Feet.
        let tick = self.tick;
        for i in 0..self.people.list.len() {
            let p = &self.people.list[i];
            if p.gone || (p.x - self.cam.x).abs() > 340.0 {
                continue;
            }
            if p.standing() && p.vx.abs() > 12.0 && tick % 6 == (p.id % 6) as u64 {
                let (l, r) = (p.body.p[LFOOT], p.body.p[RFOOT]);
                let f = if l.y > r.y { l } else { r };
                let y = p.y;
                press(&mut self.conditions.snow, f.x, y, 2, 30);
                press(&mut self.conditions.street, f.x, y, 2, 30);
            } else if p.ragdoll && tick % 10 == (p.id % 10) as u64 {
                let c = p.body.p[CHEST];
                press(&mut self.conditions.snow, c.x, c.y + 4.0, 7, 24);
                press(&mut self.conditions.street, c.x, c.y + 4.0, 7, 24);
            } else if p.standing() && !p.indoors && tick % 150 == (p.id * 37 % 150) as u64 && self.rng.chance(0.7) {
                // Breath.
                let h = p.head() + vec2(p.facing * 3.0, 1.0);
                let v = vec2(p.facing * 14.0, -8.0);
                self.world.parts_push(Particle { x: h.x, y: h.y, vx: v.x, vy: v.y, col: 0xe8f0f8, kind: PK::Dust, mat: AIR, life: 0.7, size: 2 });
            }
        }
        let feet = self.player.m.pos;
        let moving = self.player.m.vel.x.abs();
        if self.player.m.on_ground && self.player.alive() {
            let hard = self.player.land_k > 0.4 || moving > 300.0;
            if hard || tick % 7 == 0 && moving > 20.0 {
                let half = if hard { 9 } else { 3 };
                press(&mut self.conditions.snow, feet.x, feet.y, half, 16);
                press(&mut self.conditions.street, feet.x, feet.y, half, 16);
                if hard && tick % 2 == 0 {
                    self.world.parts_push(Particle { x: feet.x, y: feet.y - 1.0, vx: -self.player.facing * self.rng.f() * 90.0, vy: -self.rng.range(30.0, 110.0), col: 0xf4f8ff, kind: PK::Dust, mat: AIR, life: 0.5, size: 2 });
                }
            }
        }
        self.step_trail(dt, feet);
        self.step_ice(dt);
    }

    /// Bleeding, or dripping with somebody else: you can be followed.
    fn step_trail(&mut self, dt: f32, feet: Vec2) {
        let c = &mut self.conditions;
        c.trail_said -= dt;
        for t in c.trail.iter_mut() {
            t.1 += dt;
        }
        c.trail.retain(|t| t.1 < 45.0);
        let dripping = self.player.bloody > 0.22 || self.player.hp < self.player.max_hp * 0.5;
        if dripping && self.player.m.on_ground && self.player.alive() && (feet.x - c.trail_x).abs() > 17.0 {
            c.trail_x = feet.x;
            c.trail.push((feet, 0.0));
            if c.trail.len() > 160 {
                c.trail.remove(0);
            }
            self.world.splat(feet, 2.4, 200);
        }
        // Whoever's looking for you, and comes across it.
        if self.heat.stars == 0 || self.heat.unseen < 1.5 || self.tick % 20 != 0 || self.conditions.trail.is_empty() {
            return;
        }
        let last = self.conditions.trail.last().map(|t| t.0).unwrap_or(feet);
        let found = self.people.list.iter().find(|p| p.standing() && p.role.is_force() && !p.disarmed && self.conditions.trail.iter().any(|t| (t.0 - vec2(p.x, p.y)).length() < 26.0));
        if let Some(p) = found {
            let at = p.head() - vec2(0.0, 14.0);
            self.heat.last_known = Some(last);
            self.heat.unseen = self.heat.unseen.min(6.0);
            if self.conditions.trail_said <= 0.0 {
                self.conditions.trail_said = 9.0;
                self.bonus_text(at, "FOLLOW THE BLOOD", 0xff7060);
                self.tip(TIP_TRAIL, "You're dripping on the snow, and they can follow it. Take to the air, or the roofs.");
            }
        }
    }

    /// Cars on snow: they gather speed slowly, and lose it slower.
    fn step_ice(&mut self, _dt: f32) {
        let was = std::mem::take(&mut self.conditions.cars);
        let mut now = Vec::with_capacity(self.vehicles.list.len());
        for (i, v) in self.vehicles.list.iter_mut().enumerate() {
            if let Some(p) = was.get(i).filter(|p| (p.x - v.pos.x).abs() < 40.0 && !v.gone && !v.kind.flies()) {
                match v.state {
                    // (A crash stops them however slippery it is.)
                    VState::Drive | VState::Stop if v.kind != VKind::Tank && v.dmg.cd < 0.15 => {
                        let next = p.y + (v.vel.x - p.y) * 0.16;
                        // It keeps creeping; that counts as moving.
                        v.pos.x += (next - v.vel.x) * crate::DT;
                        v.vel.x = if next.abs() < 1.0 && v.vel.x.abs() < 1.0 { 0.0 } else { next };
                        if v.vel.x.abs() > 60.0 && (v.vel.x - p.y).abs() > 1.2 && self.world.rng.chance(0.3) {
                            let x = v.pos.x - v.facing * v.w * 0.4;
                            let vx = v.vel.x * 0.4;
                            self.world.parts_push(Particle { x, y: v.pos.y - 2.0, vx, vy: -60.0, col: 0xf0f6ff, kind: PK::Dust, mat: AIR, life: 0.5, size: 2 });
                        }
                    }
                    VState::Loose if v.vel.x.abs() < p.y.abs() && v.vel.x * p.y > 0.0 => {
                        // Along the ground, not through a wall.
                        v.vel.x += (p.y - v.vel.x) * 0.75;
                    }
                    _ => {}
                }
            }
            if matches!(v.state, VState::Drive | VState::Stop | VState::Driven) && v.vel.x.abs() > 20.0 && !v.kind.flies() {
                for s in [-0.31, 0.31] {
                    press(&mut self.conditions.snow, v.pos.x + s * v.w, v.pos.y, 3, 26);
                    press(&mut self.conditions.street, v.pos.x + s * v.w, v.pos.y, 3, 26);
                }
            }
            now.push(vec2(v.pos.x, v.vel.x));
        }
        self.conditions.cars = now;
    }

    // ------------------------------------------------------------- the storm

    /// What lightning would take near `x`, now: you, something flying, or a roof.
    pub fn highest(&self, x: f32) -> (Vec2, Option<usize>, bool) {
        const R: i32 = 90;
        let mut best = (vec2(x, self.ground()), None, false);
        for xx in (x as i32 - R).max(0)..(x as i32 + R).min(self.world.w) {
            let y = self.conditions.roof.get(xx as usize).copied().unwrap_or(-1);
            if y >= 0 && (y as f32) < best.0.y {
                best.0 = vec2(xx as f32, y as f32);
            }
        }
        for (i, v) in self.vehicles.list.iter().enumerate() {
            if !v.gone && v.state != VState::Held && (v.pos.x - x).abs() < R as f32 && v.center().y - v.h * 0.5 < best.0.y {
                best = (v.center(), Some(i), false);
            }
        }
        let h = self.player.head();
        if self.player.alive() && (h.x - x).abs() < R as f32 && h.y - 2.0 < best.0.y {
            best = (h, None, true);
        }
        best
    }

    fn step_storm(&mut self, dt: f32) {
        self.rain = self.rain.max(0.95);
        let w = self.wind();
        // Anything in the air goes with it.
        if self.player.flying {
            // You hold your place against nothing: the whole sky's moving.
            let to = self.player.m.pos + vec2(w * 85.0 * dt, 0.0);
            if !self.player.m.overlaps(&self.world, to) {
                self.player.m.pos = to;
            }
        } else if !self.player.m.on_ground {
            self.player.m.vel.x += w * 240.0 * dt;
        }
        for p in self.proj.iter_mut() {
            if !matches!(p.kind, ProjK::Bullet { .. } | ProjK::Shot { .. } | ProjK::Bolt) {
                p.vel.x += w * 420.0 * dt;
            }
        }
        for p in self.people.list.iter_mut() {
            if p.thrown > 0.0 && !p.gone && !p.held {
                for k in 0..p.body.p.len() {
                    p.body.o[k].x -= w * 460.0 * dt * crate::DT;
                }
            }
        }
        for v in self.vehicles.list.iter_mut() {
            if v.kind == VKind::Heli && !v.exploded {
                v.vel.x += w * 190.0 * dt;
                v.vel.y += (self.conditions.t * 3.1).sin() * 120.0 * dt;
            }
        }
        for p in self.world.parts.iter_mut() {
            match p.kind {
                PK::Smoke | PK::Dust | PK::Ember => p.vx += w * 420.0 * dt,
                PK::Blood | PK::Glass => p.vx += w * 90.0 * dt,
                _ => {}
            }
        }
        // Lightning gathers over the highest thing about, then goes.
        self.conditions.bolts.iter_mut().for_each(|b| b.t += dt);
        self.conditions.bolts.retain(|b| b.t < 0.34);
        match self.conditions.gather {
            None => {
                self.conditions.next_strike -= dt;
                if self.conditions.next_strike <= 0.0 {
                    let x = self.cam.x + self.rng.sym() * 270.0;
                    self.conditions.gather = Some((x, 0.85));
                }
            }
            Some((x, left)) => {
                let (at, _, you) = self.highest(x);
                self.conditions.gather_at = at;
                if left > 0.84 {
                    self.cues.push(Cue::Hum(at));
                    if you {
                        self.bonus_text(at - vec2(0.0, 22.0), "IT'S LOOKING AT YOU", 0xc0d8ff);
                        self.tip(TIP_HIGHEST, "Lightning takes the highest thing about. Get down, or stand next to something taller.");
                    }
                }
                if self.tick % 5 == 0 {
                    let v = vec2(self.rng.sym() * 60.0, -self.rng.range(30.0, 120.0));
                    self.world.parts_push(Particle { x: at.x + self.rng.sym() * 5.0, y: at.y, vx: v.x, vy: v.y, col: 0xb0d0ff, kind: PK::Spark, mat: AIR, life: 0.25, size: 1 });
                }
                self.conditions.gather = Some((x, left - dt));
                if left - dt <= 0.0 {
                    self.conditions.gather = None;
                    self.conditions.next_strike = self.rng.range(5.0, 11.0);
                    self.lightning(x);
                }
            }
        }
    }

    /// Lightning, on the highest thing within reach of `x`.
    pub fn lightning(&mut self, x: f32) {
        let (at, car, you) = self.highest(x);
        self.conditions.gather_at = at;
        // The stroke, for drawing.
        let mut pts = vec![vec2(at.x + self.rng.sym() * 70.0, -60.0)];
        let n = 14;
        for k in 1..n {
            let f = k as f32 / n as f32;
            let on = pts[0].lerp(at, f);
            pts.push(on + vec2(self.rng.sym() * 17.0, self.rng.sym() * 5.0));
        }
        pts.push(at);
        self.conditions.bolts.push(Bolt { pts, t: 0.0 });
        self.flash = self.flash.max(if self.flashes { 0.45 } else { 0.1 });
        self.cues.push(Cue::Lightning(at));
        self.cues.push(Cue::Rumble(at, 1.0));
        self.shake(0.35);
        self.fx.push(Fx::Flash { at, r: 26.0, t: 0.14 });
        if you {
            if self.powers.contains(&RKind::Static) {
                // He'd have liked that.
                self.player.energy = 100.0;
                self.bonus_text(at - vec2(0.0, 24.0), "FED", 0xa0c8ff);
            } else if self.player.hurt(34.0, vec2(0.0, 430.0)) {
                self.bonus_text(at - vec2(0.0, 24.0), "STRUCK", 0xc0d8ff);
            }
        } else if let Some(i) = car {
            self.vehicles.list[i].hurt(260.0, vec2(0.0, 200.0), false);
        } else {
            self.world.blast(at.x, at.y, 9.0, 210.0, vec2(0.0, 220.0));
            self.world.ignite(at.x as i32, at.y as i32 + 4, 5);
        }
        // Those beside it, and then along the wet ones.
        self.people.method = How::Power;
        let mut cues = std::mem::take(&mut self.cues);
        for i in 0..self.people.list.len() {
            let p = &self.people.list[i];
            if p.gone || p.held || !p.alive {
                continue;
            }
            let c = p.chest();
            let d = (c - at).length();
            if d < 34.0 || d < 90.0 && p.wet > 0.0 && self.world.line_of_sight(at - vec2(0.0, 3.0), c) {
                self.fx.push(Fx::Tracer { a: at, b: c, t: 0.16, col: 0xa0c8ff });
                self.people.hurt(i, c, (c - at).normalize_or(vec2(0.0, -1.0)) * 260.0 + vec2(0.0, -160.0), if d < 34.0 { 70.0 } else { 38.0 }, &mut self.world, &mut cues, false);
                self.people.list[i].char_k = self.people.list[i].char_k.max(0.4);
            }
        }
        self.cues = cues;
    }

    // ------------------------------------------------------------- unrest

    /// A crowd and a police line. A stand-in: swap the call in `begin_conditions` for a fuller
    /// riot when there is one.
    pub fn start_riot_simple(&mut self, x: f32) {
        let x = x.clamp(self.road.0 + 260.0, (self.road.1 - 260.0).max(self.road.0 + 261.0));
        let side = -1.0;
        let off = self.district.off_world();
        let (mut mob, mut line) = (Vec::new(), Vec::new());
        for k in 0..15 {
            let i = self.stand(Role::Civ, x + side * (46.0 + 11.0 * k as f32));
            self.people.list[i].facing = -side;
            mob.push(self.people.list[i].id);
        }
        for k in 0..8 {
            let i = self.stand(if off { Role::Armed } else { Role::Police }, x - side * (40.0 + 12.0 * k as f32));
            let p = &mut self.people.list[i];
            p.facing = side;
            p.act = Act::Reload;
            line.push(p.id);
        }
        if !off {
            let g = self.ground();
            for k in 0..2 {
                let i = self.vehicles.spawn(VKind::Armed, x - side * (190.0 + 80.0 * k as f32), g, side);
                let v = &mut self.vehicles.list[i];
                v.state = VState::Stop;
                v.cruise = 0.0;
                v.vel = Vec2::ZERO;
                v.unloaded = true;
            }
        }
        self.conditions.riot = Some(Riot { x, side, mob, line, thrown: Vec::new(), cool: 0.5, baton: 1.0 });
        self.news.push("DISORDER IN TOWN CENTRE OVER BIN COLLECTIONS, SPREADS TO OTHER GRIEVANCES".into());
    }

    fn step_riot_simple(&mut self, dt: f32) {
        let Some(mut r) = self.conditions.riot.take() else { return };
        if (r.x - self.cam.x).abs() < 1000.0 {
            r.cool -= dt;
            r.baton -= dt;
            let t = self.conditions.t;
            let you = self.player.chest();
            let shown = !self.player.disguised && self.player.alive() && (you.x - r.x).abs() < 420.0;
            let turned = |g: &Game, id: u32| g.support.rabid.iter().any(|q| q.id == id);
            let (mut mob, mut line) = (Vec::new(), Vec::new());
            // It's been rung in already. Nobody blames you for this one.
            if !shown {
                for p in self.people.list.iter_mut().filter(|p| p.role == Role::Civ && (p.x - r.x).abs() < 420.0) {
                    p.called = true;
                }
            }
            for i in 0..self.people.list.len() {
                let p = &self.people.list[i];
                if !p.standing() || p.held || turned(self, p.id) {
                    continue;
                }
                let (id, hot) = (p.id, p.fear);
                if let Some(k) = r.mob.iter().position(|m| *m == id) {
                    if hot > 0.8 || shown && (you - p.chest()).length() < 170.0 {
                        continue;
                    }
                    mob.push(i);
                    let want = r.x + r.side * (34.0 + 10.0 * k as f32 + 9.0 * (t * 0.8 + k as f32 * 1.7).sin());
                    let p = &mut self.people.list[i];
                    p.t = 1.0;
                    if (want - p.x).abs() > 9.0 {
                        p.act = Act::Walk;
                        p.target = want;
                    } else {
                        p.act = Act::Idle;
                        p.facing = -r.side;
                        if (t * 2.2 + k as f32 * 0.9).sin() > 0.1 {
                            // Fists up.
                            let aim = vec2(p.facing, -0.8 - 0.5 * (t * 9.0 + k as f32).sin());
                            let a = PoseArgs { root: vec2(p.x, p.y), facing: p.facing, phase: p.phase, pose: Pose::Aim, aim, breathe: 0.0 };
                            p.body.pose(&a, Vec2::ZERO, false);
                        }
                    }
                } else if let Some(k) = r.line.iter().position(|m| *m == id) {
                    if shown || p.act == Act::Surrender || p.act == Act::Flee || p.disarmed {
                        continue;
                    }
                    line.push(i);
                    let want = r.x - r.side * (22.0 + 11.0 * k as f32 + 7.0 * (t * 0.6 + k as f32).sin());
                    let p = &mut self.people.list[i];
                    if (want - p.x).abs() > 9.0 {
                        p.act = Act::Pursue;
                        p.beat = Some((want - 3.0, want + 3.0));
                    } else {
                        p.act = Act::Reload;
                        p.t = 0.3;
                        p.facing = r.side;
                    }
                }
            }
            if r.cool <= 0.0 && !mob.is_empty() && !line.is_empty() {
                r.cool = self.rng.range(0.4, 1.2);
                let i = *self.rng.pick(&mob);
                let from = self.people.list[i].head() + vec2(-r.side * 4.0, -4.0);
                let to = self.people.list[*self.rng.pick(&line)].chest();
                let time = 0.75;
                let g = 700.0 * self.world.grav_at(from.y);
                let d = to - from + vec2(self.rng.sym() * 16.0, 0.0);
                r.thrown.push(Missile { pos: from, vel: d / time - vec2(0.0, 0.5 * g * time), petrol: self.rng.chance(0.16), t: 0.0 });
                self.cues.push(Cue::Whoosh(from));
            }
            if r.baton <= 0.0 && !line.is_empty() {
                r.baton = self.rng.range(0.35, 0.8);
                let mut cues = std::mem::take(&mut self.cues);
                // Whichever of them's at the front.
                let i = line.iter().copied().min_by(|a, b| (self.people.list[*a].x - r.x).abs().total_cmp(&(self.people.list[*b].x - r.x).abs())).unwrap_or(line[0]);
                let me = self.people.list[i].chest();
                let near = mob.iter().copied().filter(|j| (self.people.list[*j].chest() - me).length() < 95.0).min_by(|a, b| (self.people.list[*a].chest() - me).length().total_cmp(&(self.people.list[*b].chest() - me).length()));
                if let Some(j) = near {
                    let c = self.people.list[j].chest();
                    self.people.method = How::Other;
                    self.people.hurt(j, c - vec2(0.0, 6.0), vec2(r.side * 190.0, -90.0), 15.0, &mut self.world, &mut cues, false);
                    cues.push(Cue::Punch(c));
                }
                self.cues = cues;
            }
            self.step_missiles(&mut r, dt);
        }
        self.conditions.riot = Some(r);
    }

    fn step_missiles(&mut self, r: &mut Riot, dt: f32) {
        let mut cues = std::mem::take(&mut self.cues);
        self.people.method = How::Other;
        for m in r.thrown.iter_mut() {
            m.t += dt;
            m.vel.y += 700.0 * self.world.grav_at(m.pos.y) * dt;
            m.vel.x += self.conditions.wind * 220.0 * dt;
            m.pos += m.vel * dt;
            // Over the road, in front of the shops: only the road stops them.
            let mut hit = m.pos.y >= self.ground() - 1.0;
            if !hit && m.t > 0.25 {
                if let Some(i) = self.people.list.iter().position(|p| !p.gone && !p.held && p.alive && r.line.contains(&p.id) && (p.chest() - m.pos).length() < 9.0) {
                    let v = m.vel * 0.35;
                    self.people.hurt(i, m.pos, v, 7.0, &mut self.world, &mut cues, false);
                    hit = true;
                } else if self.player.alive() && (self.player.chest() - m.pos).length() < 9.0 && self.player.hurt(3.0, m.vel * 0.2) {
                    hit = true;
                }
            }
            if hit {
                m.t = 99.0;
                if m.petrol {
                    self.world.ignite(m.pos.x as i32, m.pos.y as i32 - 3, 6);
                    cues.push(Cue::Fire(m.pos));
                    cues.push(Cue::Glass(m.pos));
                    for p in self.people.list.iter_mut().filter(|p| !p.gone && (p.chest() - m.pos).length() < 17.0) {
                        p.burning = p.burning.max(2.0);
                    }
                } else {
                    self.world.settle_cell(m.pos.x as i32, m.pos.y as i32 - 1, BRICK_RUBBLE, 4);
                }
            }
        }
        r.thrown.retain(|m| m.t < 5.0);
        self.cues = cues;
    }
}
